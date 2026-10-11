fn main() {
    // App commands must be granted explicitly by a capability file
    // (capabilities/main.json); nothing is callable by default.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "kernel_info",
            "dispatch_command",
            "view_display_list",
        ]),
    ))
    .expect("failed to run tauri-build");
}
