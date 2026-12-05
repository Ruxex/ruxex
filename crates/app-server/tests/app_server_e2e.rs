#![allow(clippy::expect_used)]

// These provider-independent v2 cases exercise the AppServer process and RPC
// surface directly. Provider-wire-format cases live in `regression.rs` and are
// included by the aggregate `just app-server-e2e` recipe.
#[rustfmt::skip]
#[path = "suite/ruxex/collaboration_mode_list.rs"]
mod collaboration_mode_list;
#[rustfmt::skip]
#[path = "suite/ruxex/config_read.rs"]
mod config_read;
#[rustfmt::skip]
#[path = "suite/ruxex/connection_handling_websocket.rs"]
mod connection_handling_websocket;
#[cfg(unix)]
#[rustfmt::skip]
#[path = "suite/ruxex/command_exec.rs"]
mod command_exec;
#[rustfmt::skip]
#[path = "suite/ruxex/experimental_api.rs"]
mod experimental_api;
#[rustfmt::skip]
#[path = "suite/ruxex/fs.rs"]
mod fs;
#[cfg(unix)]
#[rustfmt::skip]
#[path = "suite/ruxex/process_exec.rs"]
mod process_exec;
#[rustfmt::skip]
#[path = "suite/ruxex/permission_profile_list.rs"]
mod permission_profile_list;
#[rustfmt::skip]
#[path = "suite/ruxex/request_validation.rs"]
mod request_validation;
#[rustfmt::skip]
#[path = "suite/ruxex/rollout_compress_tests.rs"]
mod rollout_compress;
#[rustfmt::skip]
#[path = "suite/ruxex/server_diagnostics.rs"]
mod server_diagnostics;
#[rustfmt::skip]
#[path = "suite/ruxex/session_end.rs"]
mod session_end;
#[rustfmt::skip]
#[path = "suite/ruxex/thread_loaded_list.rs"]
mod thread_loaded_list;
#[rustfmt::skip]
#[path = "suite/ruxex/thread_delete.rs"]
mod thread_delete;
#[rustfmt::skip]
#[path = "suite/ruxex/thread_sections.rs"]
mod thread_sections;
#[rustfmt::skip]
#[path = "suite/ruxex/thread_token_usage.rs"]
mod thread_token_usage;
#[rustfmt::skip]
#[path = "suite/ruxex/user_verification.rs"]
mod user_verification;
#[rustfmt::skip]
#[path = "suite/fuzzy_file_search.rs"]
mod fuzzy_file_search;
