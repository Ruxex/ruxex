use anyhow::Result;
use app_test_support::MockResponsesConfig;
use app_test_support::TestAppServer;
use app_test_support::create_mock_responses_server_repeating_assistant;
use ruxex_app_server_protocol::AskForApproval;
use ruxex_app_server_protocol::ConfigReadParams;
use ruxex_app_server_protocol::ConfigReadResponse;
use pretty_assertions::assert_eq;
use tempfile::TempDir;
use tokio::time::timeout;

const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

#[tokio::test]
async fn config_read_accepts_relative_cwd_and_picks_up_external_edits() -> Result<()> {
    let model_server = create_mock_responses_server_repeating_assistant("Done").await;
    let ruxex_home = TempDir::new()?;
    MockResponsesConfig::new(&model_server.uri())
        .with_model("before")
        .write(ruxex_home.path())?;

    let mut app_server = TestAppServer::builder()
        .with_ruxex_home(ruxex_home.path())
        .without_auto_env()
        .build_initialized_with_timeout(READ_TIMEOUT)
        .await?;

    let mut observed_policies = Vec::new();
    for (model, policy) in [("mock-model", "never"), ("mock-model", "on-request")] {
        MockResponsesConfig::new(&model_server.uri())
            .with_model(model)
            .with_approval_policy(policy)
            .write(ruxex_home.path())?;
        let request_id = app_server
            .send_config_read_request(ConfigReadParams {
                include_layers: false,
                cwd: Some(".".into()),
            })
            .await?;
        let response: ConfigReadResponse =
            timeout(READ_TIMEOUT, app_server.read_response(request_id)).await??;
        observed_policies.push(response.config.approval_policy);
    }

    assert_eq!(
        observed_policies,
        [Some(AskForApproval::Never), Some(AskForApproval::OnRequest)]
    );
    Ok(())
}
