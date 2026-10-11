//! Pattern CAD desktop shell (P1-009).
//!
//! Security model for the native bridge:
//! * IPC commands (`kernel_info`, `dispatch_command`, `view_display_list`) must
//!   each be granted by `capabilities/main.json` (build.rs app manifest).
//! * No shell/fs/http/process plugins are installed.
//! * Every invocation is validated by [`bridge::validate_invocation`]: the
//!   command ID must be on the Phase 1 allowlist and the argument payload is
//!   size- and shape-bounded before any kernel code sees it.
//! * The bridge never accepts geometry from the UI as truth; domain commands
//!   are executed by the Rust kernel (wired in P1-015/P1-043).

pub mod bridge;
pub mod kernel;

use bridge::{BridgeError, BridgeResponse, KernelInfo};
use kernel::KernelState;
use std::sync::Mutex;

#[tauri::command]
fn kernel_info() -> KernelInfo {
    bridge::kernel_info()
}

#[tauri::command]
fn dispatch_command(invocation: serde_json::Value) -> Result<BridgeResponse, BridgeError> {
    bridge::handle(invocation)
}

/// Transient display projection at `zoom` (P1-041). Read-only.
#[tauri::command]
fn view_display_list(
    zoom: f64,
    state: tauri::State<'_, Mutex<KernelState>>,
) -> Result<pattern_view::DisplayList, BridgeError> {
    let k = state.lock().map_err(|_| BridgeError::MalformedInvocation)?;
    k.display_list(zoom)
}

pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(KernelState::synthetic_demo()))
        .invoke_handler(tauri::generate_handler![
            kernel_info,
            dispatch_command,
            view_display_list
        ])
        .run(tauri::generate_context!())
        .expect("error while running Pattern CAD desktop");
}
