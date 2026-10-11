use pattern_cli::{synthetic_package, verify};
use std::process::ExitCode;

const USAGE: &str = "usage:\n  pattern-kernel verify <path>\n  pattern-kernel validate-plan-synthetic <plan.json> [<body-profile.json> <style-spec.json>]\n  pattern-kernel synthetic-package --tenant <uuid> --project <uuid> --revision <uuid> [--parent <uuid>] [--created-at <rfc3339>] --out <path>";
// Hard ceiling before reading; the reader applies its own budgets afterwards.
const MAX_FILE_BYTES: u64 = 256 << 20;

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(64)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("verify") if args.len() == 2 => {
            let path = &args[1];
            let bytes = match std::fs::metadata(path) {
                Ok(m) if m.len() > MAX_FILE_BYTES => {
                    Err("package exceeds the size budget".to_string())
                }
                Ok(_) => std::fs::read(path).map_err(|e| e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            let outcome = match bytes {
                Ok(b) => verify(&b),
                Err(e) => pattern_cli::VerifyOutcome {
                    schema_version: pattern_cli::OUTCOME_SCHEMA,
                    ok: false,
                    engine_version: pattern_validation::ENGINE_VERSION,
                    error: Some(e),
                    package: None,
                },
            };
            println!("{}", serde_json::to_string(&outcome).expect("serialisable"));
            if outcome.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
        Some("validate-plan-synthetic") if args.len() == 2 || args.len() == 4 => {
            let read = |p: &String| match std::fs::metadata(p) {
                Ok(m) if m.len() <= 1 << 20 => std::fs::read(p).ok(),
                _ => None,
            };
            let files: Vec<Option<Vec<u8>>> = args[1..].iter().map(read).collect();
            if files.iter().any(Option::is_none) {
                return usage();
            }
            let files: Vec<Vec<u8>> = files.into_iter().flatten().collect();
            let check = match files.as_slice() {
                [plan] => pattern_cli::validate_plan_synthetic(plan),
                [plan, body, style] => {
                    pattern_cli::validate_plan_synthetic_with(plan, Some((body, style)))
                }
                _ => return usage(),
            };
            println!("{}", serde_json::to_string(&check).expect("serialisable"));
            if check.valid {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
        Some("synthetic-package") => {
            let mut flags = std::collections::BTreeMap::new();
            let mut it = args[1..].iter();
            while let Some(k) = it.next() {
                let Some(v) = it.next() else { return usage() };
                flags.insert(k.as_str(), v.as_str());
            }
            fn id<T: std::str::FromStr>(
                flags: &std::collections::BTreeMap<&str, &str>,
                k: &str,
            ) -> Option<Result<T, ()>> {
                flags.get(k).map(|v| v.parse().map_err(|_| ()))
            }
            let (Some(Ok(t)), Some(Ok(p)), Some(Ok(r)), Some(out)) = (
                id(&flags, "--tenant"),
                id(&flags, "--project"),
                id(&flags, "--revision"),
                flags.get("--out"),
            ) else {
                return usage();
            };
            let parent = match id(&flags, "--parent") {
                None => None,
                Some(Ok(q)) => Some(q),
                Some(Err(())) => return usage(),
            };
            let created = flags
                .get("--created-at")
                .copied()
                .unwrap_or("2026-10-11T00:00:00Z");
            match synthetic_package(t, p, r, parent, created) {
                Ok(bytes) => match std::fs::write(out, bytes) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("{e}");
                        ExitCode::from(1)
                    }
                },
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(1)
                }
            }
        }
        _ => usage(),
    }
}
