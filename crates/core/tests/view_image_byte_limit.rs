#![cfg(not(target_os = "windows"))]

use anyhow::Context;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use core_test_support::responses;
use core_test_support::responses::ev_assistant_message;
use core_test_support::responses::ev_completed;
use core_test_support::responses::ev_function_call;
use core_test_support::responses::ev_response_created;
use core_test_support::responses::sse;
use core_test_support::skip_if_no_network;
use core_test_support::test_ruxex::TestRuxex;
use core_test_support::test_ruxex::test_ruxex;
use core_test_support::test_ruxex::turn_permission_fields;
use core_test_support::wait_for_event_with_timeout;
use image::DynamicImage;
use image::ImageBuffer;
use image::Rgba;
use ruxex_core::TurnInputRequest;
use ruxex_protocol::config_types::CollaborationMode;
use ruxex_protocol::config_types::ModeKind;
use ruxex_protocol::config_types::Settings;
use ruxex_protocol::models::PermissionProfile;
use ruxex_protocol::protocol::AskForApproval;
use ruxex_protocol::protocol::EventMsg;
use ruxex_protocol::protocol::ThreadSettingsOverrides;
use ruxex_protocol::user_input::UserInput;
use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;

const IMAGE_LIMIT: usize = 50_000;

fn noisy_png_bytes(size: u32) -> anyhow::Result<Vec<u8>> {
    let mut state = 0x1234_5678_u32;
    let image = ImageBuffer::from_fn(size, size, |_, _| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        Rgba([state as u8, (state >> 8) as u8, (state >> 16) as u8, 255])
    });
    let mut cursor = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image).write_to(&mut cursor, image::ImageFormat::Png)?;
    Ok(cursor.into_inner())
}

fn disabled_user_turn(test: &TestRuxex, model: String) -> TurnInputRequest {
    let (sandbox_policy, permission_profile) =
        turn_permission_fields(PermissionProfile::Disabled, test.config.cwd.as_path());
    TurnInputRequest::user_input(vec![UserInput::Text {
        text: "inspect this image".into(),
        text_elements: Vec::new(),
    }])
    .with_thread_settings(ThreadSettingsOverrides {
        approval_policy: Some(AskForApproval::Never),
        sandbox_policy: Some(sandbox_policy),
        permission_profile,
        collaboration_mode: Some(CollaborationMode {
            mode: ModeKind::Default,
            settings: Settings {
                model,
                reasoning_effort: None,
                developer_instructions: None,
            },
        }),
        ..Default::default()
    })
}

async fn write_image(test: &TestRuxex, relative_path: &str, bytes: Vec<u8>) -> anyhow::Result<()> {
    let path = test.config.cwd.as_path().join(relative_path);
    let parent = path.parent().context("image parent directory")?;
    tokio::fs::create_dir_all(parent).await?;
    tokio::fs::write(path, bytes).await?;
    Ok(())
}

async fn recorded_view_image_bytes(
    rollout_path: &std::path::Path,
    call_id: &str,
) -> anyhow::Result<Vec<u8>> {
    let rollout = ruxex_rollout::RolloutRecorder::get_rollout_history(rollout_path).await?;
    let mut image_bytes = None;
    rollout.scan_rollout_items(|item| {
        if let ruxex_history::RolloutItem::ResponseItem(envelope) = item
            && let ruxex_protocol::models::ResponseItem::FunctionCallOutput {
                call_id: Some(recorded_call_id),
                output,
                ..
            } = &envelope.item
            && recorded_call_id == call_id
            && let Some(
                [
                    ruxex_protocol::models::FunctionCallOutputContentItem::InputImage {
                        image: ruxex_protocol::models::ImageReference::Inline { image_url },
                        ..
                    },
                ],
            ) = output.content_items()
            && let Some((_, payload)) = image_url.split_once(',')
        {
            image_bytes = BASE64_STANDARD.decode(payload).ok();
            return true;
        }
        false
    });
    image_bytes.context("rollout should contain inline view_image data")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn view_image_respects_provider_byte_cap_before_request_and_rollout() -> anyhow::Result<()> {
    skip_if_no_network!(Ok(()));

    let server = responses::start_mock_server().await;
    let mut builder = test_ruxex().with_config(|config| {
        config.model_provider.max_image_bytes = Some(IMAGE_LIMIT as u64);
    });
    let test = builder.build_with_auto_env(&server).await?;
    let relative_path = "assets/noisy.png";
    write_image(&test, relative_path, noisy_png_bytes(512)?).await?;

    responses::mount_sse_once(
        &server,
        sse(vec![
            ev_response_created("resp-view-image-cap-1"),
            ev_function_call(
                "view-image-cap-call",
                "view_image",
                &serde_json::json!({ "path": relative_path }).to_string(),
            ),
            ev_completed("resp-view-image-cap-1"),
        ]),
    )
    .await;
    let request_mock = responses::mount_sse_once(
        &server,
        sse(vec![
            ev_assistant_message("msg-view-image-cap", "done"),
            ev_completed("resp-view-image-cap-2"),
        ]),
    )
    .await;

    test.ruxex
        .start_or_steer_turn(disabled_user_turn(
            &test,
            test.session_configured.model.clone(),
        ))
        .await?;
    wait_for_event_with_timeout(
        &test.ruxex,
        |event| matches!(event, EventMsg::TurnComplete(_)),
        Duration::from_secs(30),
    )
    .await;

    let request = request_mock.single_request();
    let call_output = request.function_call_output("view-image-cap-call");
    let image_url = call_output["output"][0]["image_url"]
        .as_str()
        .context("view_image output should contain an image URL")?;
    let payload = image_url
        .split_once(',')
        .context("view_image output should be a data URL")?
        .1;
    assert!(BASE64_STANDARD.decode(payload)?.len() <= IMAGE_LIMIT);

    test.ruxex.ensure_rollout_materialized().await;
    test.ruxex.flush_rollout().await?;
    let rollout = ruxex_rollout::RolloutRecorder::get_rollout_history(
        &test.ruxex.rollout_path().context("rollout path")?,
    )
    .await?;
    let mut recorded_image_bytes = None;
    rollout.scan_rollout_items(|item| {
        if let ruxex_history::RolloutItem::ResponseItem(envelope) = item
            && let ruxex_protocol::models::ResponseItem::FunctionCallOutput {
                call_id: Some(call_id),
                output,
                ..
            } = &envelope.item
            && call_id == "view-image-cap-call"
            && let Some(
                [
                    ruxex_protocol::models::FunctionCallOutputContentItem::InputImage {
                        image: ruxex_protocol::models::ImageReference::Inline { image_url },
                        ..
                    },
                ],
            ) = output.content_items()
            && let Some((_, payload)) = image_url.split_once(',')
        {
            recorded_image_bytes = BASE64_STANDARD.decode(payload).ok();
            return true;
        }
        false
    });
    assert!(
        recorded_image_bytes
            .context("rollout should contain the prepared view_image")?
            .len()
            <= IMAGE_LIMIT
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_applies_current_provider_byte_cap_without_rewriting_rollout() -> anyhow::Result<()>
{
    skip_if_no_network!(Ok(()));

    let server = responses::start_mock_server().await;
    let mut initial_builder = test_ruxex();
    let initial = initial_builder.build_with_auto_env(&server).await?;
    let relative_path = "assets/legacy-noisy.png";
    write_image(&initial, relative_path, noisy_png_bytes(512)?).await?;
    responses::mount_sse_once(
        &server,
        sse(vec![
            ev_response_created("resp-legacy-image-1"),
            ev_function_call(
                "legacy-view-image-call",
                "view_image",
                &serde_json::json!({ "path": relative_path }).to_string(),
            ),
            ev_completed("resp-legacy-image-1"),
        ]),
    )
    .await;
    responses::mount_sse_once(
        &server,
        sse(vec![
            ev_assistant_message("msg-legacy-image", "saved"),
            ev_completed("resp-legacy-image-2"),
        ]),
    )
    .await;
    initial
        .ruxex
        .start_or_steer_turn(disabled_user_turn(
            &initial,
            initial.session_configured.model.clone(),
        ))
        .await?;
    wait_for_event_with_timeout(
        &initial.ruxex,
        |event| matches!(event, EventMsg::TurnComplete(_)),
        Duration::from_secs(30),
    )
    .await;

    initial.ruxex.ensure_rollout_materialized().await;
    initial.ruxex.flush_rollout().await?;
    let rollout_path = initial.ruxex.rollout_path().context("rollout path")?;
    let original_recorded_image =
        recorded_view_image_bytes(&rollout_path, "legacy-view-image-call").await?;
    initial.ruxex.shutdown_and_wait().await?;

    let mut resume_builder = test_ruxex().with_config(|config| {
        config.model_provider.max_image_bytes = Some(IMAGE_LIMIT as u64);
    });
    let resumed = resume_builder
        .resume(&server, Arc::clone(&initial.home), rollout_path.clone())
        .await?;
    assert_eq!(
        recorded_view_image_bytes(&rollout_path, "legacy-view-image-call").await?,
        original_recorded_image,
        "resuming must leave the recorded image bytes unchanged"
    );

    let next_request_mock = responses::mount_sse_once(
        &server,
        sse(vec![
            ev_assistant_message("msg-after-replay", "done"),
            ev_completed("resp-after-replay"),
        ]),
    )
    .await;
    resumed
        .ruxex
        .start_or_steer_turn(disabled_user_turn(
            &resumed,
            resumed.session_configured.model.clone(),
        ))
        .await?;
    wait_for_event_with_timeout(
        &resumed.ruxex,
        |event| matches!(event, EventMsg::TurnComplete(_)),
        Duration::from_secs(30),
    )
    .await;

    let request = next_request_mock.single_request();
    let call_output = request.function_call_output("legacy-view-image-call");
    let image_url = call_output["output"][0]["image_url"]
        .as_str()
        .context("replayed view_image should remain an image")?;
    let payload = image_url
        .split_once(',')
        .context("replayed image should be a data URL")?
        .1;
    assert!(BASE64_STANDARD.decode(payload)?.len() <= IMAGE_LIMIT);
    Ok(())
}
