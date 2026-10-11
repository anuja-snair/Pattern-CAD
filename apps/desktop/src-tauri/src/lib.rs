//! Pattern CAD desktop shell (P1-009).
//!
//! Security model for the native bridge:
//! * Only two IPC commands exist (`kernel_info`, `dispatch_command`) and both
//!   must be granted by `capabilities/main.json` (build.rs app manifest).
//! * No shell/fs/http/process plugins are installed.
//! * Every invocation is validated by [`bridge::validate_invocation`]: the
//!   command ID must be on the Phase 1 allowlist and the argument payload is
//!   size- and shape-bounded before any kernel code sees it.
//! * The bridge never accepts geometry from the UI as truth; domain commands
//!   are executed by the Rust kernel (wired in P1-015/P1-043).

pub mod bridge;

use bridge::{BridgeError, BridgeResponse, KernelInfo};

#[tauri::command]
fn kernel_info() -> KernelInfo {
    bridge::kernel_info()
}

#[tauri::command]
fn dispatch_command(invocation: serde_json::Value) -> Result<BridgeResponse, BridgeError> {
    bridge::handle(invocation)
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![kernel_info, dispatch_command])
        .run(tauri::generate_context!())
        .expect("error while running Pattern CAD desktop");
}
