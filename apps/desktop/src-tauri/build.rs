const APP_COMMANDS: [&str; 11] = [
    "kernel_info",
    "dispatch_command",
    "view_display_list",
    "editor_pointer",
    "editor_type_delta",
    "editor_accept",
    "editor_cancel",
    "editor_state",
    "editor_inspector",
    "interchange_inspect",
    "interchange_export",
];

fn main() {
    // App commands must be granted explicitly by a capability file
    // (capabilities/main.json); nothing is callable by default.
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&APP_COMMANDS)),
    )
    .expect("failed to run tauri-build");
}
