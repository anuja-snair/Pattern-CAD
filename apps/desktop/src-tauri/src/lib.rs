//! Pattern CAD desktop shell (P1-009).
//!
//! Security model for the native bridge:
//! * Every IPC command (see `APP_COMMANDS` in build.rs) must be granted by
//!   `capabilities/main.json`; nothing is callable by default.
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

type Kernel<'a> = tauri::State<'a, Mutex<KernelState>>;

fn lock<'a>(k: &'a Kernel<'_>) -> Result<std::sync::MutexGuard<'a, KernelState>, BridgeError> {
    k.lock()
        .map_err(|_| BridgeError::Refused("kernel state unavailable".into()))
}

#[tauri::command]
fn dispatch_command(
    invocation: serde_json::Value,
    kernel: Kernel<'_>,
) -> Result<BridgeResponse, BridgeError> {
    bridge::handle(invocation, &mut *lock(&kernel)?)
}

/// Transient display projection at `zoom` (P1-041). Read-only.
#[tauri::command]
fn view_display_list(
    zoom: f64,
    kernel: Kernel<'_>,
) -> Result<pattern_view::DisplayList, BridgeError> {
    lock(&kernel)?.display_list(zoom)
}

/// Pointer intent in model millimetres (P1-042/P1-043).
#[tauri::command]
fn editor_pointer(
    args: kernel::PointerArgs,
    kernel: Kernel<'_>,
) -> Result<pattern_editor::EditorState, BridgeError> {
    lock(&kernel)?.pointer(args)
}

/// Typed delta for the active tool step (exact, no snapping).
#[tauri::command]
fn editor_type_delta(
    dx_mm: f64,
    dy_mm: f64,
    kernel: Kernel<'_>,
) -> Result<pattern_editor::EditorState, BridgeError> {
    lock(&kernel)?.type_delta(dx_mm, dy_mm)
}

#[tauri::command]
fn editor_accept(kernel: Kernel<'_>) -> Result<pattern_editor::EditorState, BridgeError> {
    lock(&kernel)?.accept()
}

#[tauri::command]
fn editor_cancel(kernel: Kernel<'_>) -> Result<pattern_editor::EditorState, BridgeError> {
    Ok(lock(&kernel)?.cancel())
}

#[tauri::command]
fn editor_state(kernel: Kernel<'_>) -> Result<pattern_editor::EditorState, BridgeError> {
    Ok(lock(&kernel)?.state())
}

/// Pattern Interchange Inspector: untrusted DXF text + explicit units choice (P1-049).
#[tauri::command]
fn interchange_inspect(
    text: String,
    units: Option<String>,
    kernel: Kernel<'_>,
) -> Result<pattern_interchange::InspectionReport, BridgeError> {
    lock(&kernel)?.inspect_dxf(&text, units.as_deref())
}

/// DXF export with loss report and semantic round trip (P1-050).
#[tauri::command]
fn interchange_export(kernel: Kernel<'_>) -> Result<kernel::DxfExport, BridgeError> {
    lock(&kernel)?.export_dxf()
}

#[tauri::command]
fn editor_inspector(kernel: Kernel<'_>) -> Result<Option<pattern_view::Inspector>, BridgeError> {
    Ok(lock(&kernel)?.inspector())
}

/// Headless installer smoke check (P1-056/P1-057). Exercises the bundled
/// kernel without opening a window: kernel identity, a display projection of the
/// synthetic demo and a DXF export round trip. Contains no body data.
#[derive(Debug, serde::Serialize)]
pub struct SelfCheck {
    pub schema_version: &'static str,
    pub app_version: &'static str,
    pub kernel: KernelInfo,
    pub synthetic: bool,
    pub pieces: usize,
    pub dxf_round_trip_passed: bool,
    pub passed: bool,
}

pub fn self_check() -> Result<SelfCheck, BridgeError> {
    let mut state = KernelState::synthetic_demo();
    let list = state.display_list(1.0)?;
    let export = state.export_dxf()?;
    let pieces = list.pieces.len();
    let passed = pieces > 0 && export.report.passed;
    Ok(SelfCheck {
        schema_version: "desktop-self-check/0.1",
        app_version: env!("CARGO_PKG_VERSION"),
        kernel: bridge::kernel_info(),
        synthetic: list.synthetic,
        pieces,
        dxf_round_trip_passed: export.report.passed,
        passed,
    })
}

pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(KernelState::synthetic_demo()))
        .invoke_handler(tauri::generate_handler![
            kernel_info,
            dispatch_command,
            view_display_list,
            editor_pointer,
            editor_type_delta,
            editor_accept,
            editor_cancel,
            editor_state,
            editor_inspector,
            interchange_inspect,
            interchange_export
        ])
        .run(tauri::generate_context!())
        .expect("error while running Pattern CAD desktop");
}

#[cfg(test)]
mod tests {
    #[test]
    fn self_check_passes_on_synthetic_demo() {
        let r = super::self_check().expect("self check");
        assert!(r.passed);
        assert!(r.synthetic, "self check must only ever see synthetic data");
        assert!(r.pieces > 0);
        assert!(r.dxf_round_trip_passed);
    }
}
