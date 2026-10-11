#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// `pattern-cad-desktop --self-check <out.json>` runs the headless kernel smoke
/// check used by the installer pipelines and exits 0 only if it passed. The
/// result is written to a file because release builds on Windows have no console.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--self-check") {
        let Some(out) = args.get(2) else {
            std::process::exit(2);
        };
        let (json, ok) = match pattern_cad_desktop::self_check() {
            Ok(r) => (
                serde_json::to_string_pretty(&r).unwrap_or_default(),
                r.passed,
            ),
            Err(e) => (format!("{{\"error\":{:?}}}", e.to_string()), false),
        };
        if std::fs::write(out, json).is_err() {
            std::process::exit(3);
        }
        std::process::exit(i32::from(!ok));
    }
    pattern_cad_desktop::run();
}
