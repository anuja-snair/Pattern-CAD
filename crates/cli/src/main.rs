use pattern_cli::{synthetic_package, verify};
use std::process::ExitCode;

const USAGE: &str = "usage:\n  pattern-kernel verify <path>\n  pattern-kernel validate-plan-synthetic <plan.json> [<body-profile.json> <style-spec.json>]\n  pattern-kernel dxf-inspect <file.dxf> [mm|cm|m|in]\n  pattern-kernel dxf-export <file.pattx> --out <file.dxf>\n  pattern-kernel sync <state-dir> <tenant> <project> enqueue <file.pattx> [<resolves,...>] | next <out.pattx> | complete <revision> <outcome.json> | remote <state.json> | cache <revision> <file.pattx> | status\n  pattern-kernel draft <file.draft> <inputs.json> --out <file.pattx> [--report <report.json>] [--svg <drawing.svg>] [--display <display.json>] [--created-at <rfc3339>]\n  pattern-kernel draft-describe <file.draft>\n  pattern-kernel synthetic-package --tenant <uuid> --project <uuid> --revision <uuid> [--parent <uuid>] [--created-at <rfc3339>] --out <path>";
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
        Some("dxf-inspect") if args.len() == 2 || args.len() == 3 => {
            use pattern_domain::units::boundary::LengthUnit;
            let units = match args.get(2).map(String::as_str) {
                None => None,
                Some("mm") => Some(LengthUnit::Millimetre),
                Some("cm") => Some(LengthUnit::Centimetre),
                Some("m") => Some(LengthUnit::Metre),
                Some("in") => Some(LengthUnit::Inch),
                Some(_) => return usage(),
            };
            let bytes = match std::fs::metadata(&args[1]) {
                Ok(m) if m.len() <= 32 << 20 => std::fs::read(&args[1]).unwrap_or_default(),
                _ => return usage(),
            };
            match pattern_cli::dxf_inspect(&bytes, units) {
                Ok(r) => {
                    println!("{}", serde_json::to_string(&r).expect("serialisable"));
                    if r.importable {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(2)
                    }
                }
                Err(e) => {
                    println!("{}", serde_json::json!({"error": e}));
                    ExitCode::from(2)
                }
            }
        }
        Some("dxf-export") if args.len() == 4 && args[2] == "--out" => {
            let bytes = match std::fs::metadata(&args[1]) {
                Ok(m) if m.len() <= MAX_FILE_BYTES => std::fs::read(&args[1]).unwrap_or_default(),
                _ => return usage(),
            };
            match pattern_cli::dxf_export(&bytes) {
                Ok((dxf, report)) => {
                    if let Err(e) = std::fs::write(&args[3], dxf) {
                        eprintln!("{e}");
                        return ExitCode::from(1);
                    }
                    println!("{}", serde_json::to_string(&report).expect("serialisable"));
                    if report.passed {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(2)
                    }
                }
                Err(e) => {
                    println!("{}", serde_json::json!({"error": e}));
                    ExitCode::from(2)
                }
            }
        }
        Some("sync") if args.len() >= 5 => match pattern_cli::sync_command(&args[1..]) {
            Ok(v) => {
                println!("{v}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                println!("{}", serde_json::json!({"error": e}));
                ExitCode::from(2)
            }
        },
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
        Some("draft-describe") if args.len() == 2 => {
            let src = match std::fs::metadata(&args[1]) {
                Ok(m) if m.len() <= 256 << 10 => std::fs::read(&args[1]).ok(),
                _ => None,
            };
            let parsed = src
                .ok_or_else(|| "draft file is missing or exceeds its size budget".to_string())
                .and_then(|b| {
                    String::from_utf8(b).map_err(|_| "draft source is not UTF-8".to_string())
                })
                .and_then(|s| pattern_draft::parse(&s).map_err(|e| e.to_string()));
            match parsed {
                Ok(d) => {
                    let desc = pattern_draft::describe(
                        &d,
                        &pattern_domain::ToleranceProfile::synthetic_dev(),
                    );
                    println!("{}", serde_json::to_string(&desc).expect("serialisable"));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("{}", serde_json::json!({"ok": false, "error": e}));
                    ExitCode::from(2)
                }
            }
        }
        Some("draft") if args.len() >= 5 && args.len() % 2 == 1 => {
            let mut flags = std::collections::BTreeMap::new();
            for pair in args[3..].chunks(2) {
                if !matches!(
                    pair[0].as_str(),
                    "--out" | "--report" | "--svg" | "--display" | "--created-at"
                ) || flags.insert(pair[0].as_str(), pair[1].as_str()).is_some()
                {
                    return usage();
                }
            }
            let Some(out) = flags.get("--out") else {
                return usage();
            };
            let read = |p: &str, max: u64| match std::fs::metadata(p) {
                Ok(m) if m.len() <= max => std::fs::read(p).ok(),
                _ => None,
            };
            let (Some(src), Some(inputs)) = (read(&args[1], 256 << 10), read(&args[2], 64 << 10))
            else {
                println!(
                    "{}",
                    serde_json::json!({"ok": false, "error": "draft or inputs file is missing or exceeds its size budget"})
                );
                return ExitCode::from(2);
            };
            let created = flags
                .get("--created-at")
                .copied()
                .unwrap_or("2026-10-12T00:00:00Z");
            match pattern_cli::draft::draft(&src, &inputs, created) {
                Ok(o) => {
                    let report = serde_json::to_string_pretty(&o.report).expect("serialisable");
                    let mut writes = vec![(out.to_string(), o.pattx)];
                    if let Some(p) = flags.get("--report") {
                        writes.push((p.to_string(), format!("{report}\n").into_bytes()));
                    }
                    if let Some(p) = flags.get("--svg") {
                        let title = format!("{} v{}", o.report.draft, o.report.draft_version);
                        let svg =
                            pattern_cli::draft::svg(&o.project, &title, o.report.notice, true);
                        writes.push((p.to_string(), svg.into_bytes()));
                    }
                    if let Some(p) = flags.get("--display") {
                        writes.push((
                            p.to_string(),
                            pattern_cli::draft::display(&o.project).into_bytes(),
                        ));
                    }
                    for (p, bytes) in writes {
                        if let Err(e) = std::fs::write(&p, bytes) {
                            eprintln!("{p}: {e}");
                            return ExitCode::from(1);
                        }
                    }
                    println!(
                        "{}",
                        serde_json::json!({
                            "ok": true,
                            "draft": o.report.draft,
                            "pieces": o.report.pieces.len(),
                            "validation_findings": o.report.validation_findings,
                            "open_items": o.report.open_items.len(),
                        })
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("{}", serde_json::json!({"ok": false, "error": e}));
                    ExitCode::from(2)
                }
            }
        }
        _ => usage(),
    }
}
