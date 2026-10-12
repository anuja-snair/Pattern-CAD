//! SPIKE-001: draft → verified `.pattx` + report + SVG, byte-exact goldens,
//! robustness over varied inputs and the DXF round trip.
//! Regenerate goldens after a reviewed change with `UPDATE_GOLDEN=1`.

use pattern_cli::draft::{draft, svg};
use pattern_draft::DraftInputs;
use std::path::PathBuf;

const CREATED: &str = "2026-10-12T00:00:00Z";

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/drafts/zarapkar_pleated_pants")
}

fn source() -> Vec<u8> {
    std::fs::read(dir().join("pleated_pants.draft")).unwrap()
}

fn book_inputs() -> DraftInputs {
    pattern_draft::parse_inputs(&std::fs::read(dir().join("inputs_book_example.json")).unwrap())
        .unwrap()
}

fn golden(name: &str, bytes: &[u8]) {
    let path = dir().join("expected").join(name);
    if std::env::var("UPDATE_GOLDEN").as_deref() == Ok("1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
    }
    let want = std::fs::read(&path)
        .unwrap_or_else(|_| panic!("missing golden {name}; run with UPDATE_GOLDEN=1"));
    assert!(
        want == bytes,
        "{name} differs from the committed golden (UPDATE_GOLDEN=1 after review)"
    );
}

#[test]
fn prototype_matches_goldens() {
    let inputs = std::fs::read(dir().join("inputs_book_example.json")).unwrap();
    let out = draft(&source(), &inputs, CREATED).unwrap();
    golden("pleated_pants.pattx", &out.pattx);
    golden(
        "report.json",
        format!("{}\n", serde_json::to_string_pretty(&out.report).unwrap()).as_bytes(),
    );
    let title = format!("{} v{}", out.report.draft, out.report.draft_version);
    golden(
        "preview.svg",
        svg(&out.project, &title, out.report.notice, true).as_bytes(),
    );
    // The package verifies and carries the production block.
    let v = pattern_cli::verify(&out.pattx);
    assert!(v.ok, "{:?}", v.error);
    let pkg = v.package.unwrap();
    assert_eq!(
        pkg.restriction_labels,
        vec!["SYNTHETIC_NOT_FOR_PRODUCTION".to_string()]
    );
    assert_eq!(pkg.error_findings, 0);
}

#[test]
fn prototype_is_deterministic() {
    let inputs = std::fs::read(dir().join("inputs_book_example.json")).unwrap();
    let a = draft(&source(), &inputs, CREATED).unwrap();
    let b = draft(&source(), &inputs, CREATED).unwrap();
    assert_eq!(a.pattx, b.pattx);
}

/// Every measurement varied by ±10 % (singly and together) and every parameter
/// range end: the geometry stays valid (no self-intersection, closed loops).
/// This is a robustness check of the encoding, not a fit claim.
#[test]
fn prototype_stays_valid_over_varied_inputs() {
    let base = book_inputs();
    let mut cases: Vec<DraftInputs> = Vec::new();
    for k in base.measurements_mm.keys() {
        for f in [0.9, 1.1] {
            let mut c = base.clone();
            *c.measurements_mm.get_mut(k).unwrap() *= f;
            cases.push(c);
        }
    }
    for f in [0.9, 1.1] {
        let mut c = base.clone();
        c.measurements_mm.values_mut().for_each(|v| *v *= f);
        cases.push(c);
    }
    for (fork, rise) in [(50.0, 25.0), (65.0, 40.0), (50.0, 40.0), (65.0, 25.0)] {
        let mut c = base.clone();
        c.params_mm.insert("back_fork_extension".into(), fork);
        c.params_mm.insert("back_rise_extension".into(), rise);
        cases.push(c);
    }
    for hem in [50.0, 90.0] {
        let mut c = base.clone();
        c.params_mm.insert("hem_inturn".into(), hem);
        cases.push(c);
    }
    let src = String::from_utf8(source()).unwrap();
    for (i, c) in cases.iter().enumerate() {
        let (_, report) = pattern_draft::run(&src, c, &pattern_draft::Identity::default())
            .unwrap_or_else(|e| panic!("case {i}: {e}"));
        assert_eq!(
            report.validation_findings,
            vec!["M1.RESTRICTION.SYNTHETIC"],
            "case {i}"
        );
    }
}

#[test]
fn prototype_exports_to_dxf_with_round_trip() {
    let inputs = std::fs::read(dir().join("inputs_book_example.json")).unwrap();
    let out = draft(&source(), &inputs, CREATED).unwrap();
    let (dxf, report) = pattern_cli::dxf_export(&out.pattx).unwrap();
    assert!(report.passed);
    assert!(!dxf.is_empty());
    // Both pieces carry a cutting line on PCAD_CUT, and it survives the re-read.
    let cut_checks: Vec<_> = report
        .checks
        .iter()
        .filter(|c| c.check == "cut_line")
        .collect();
    assert_eq!(cut_checks.len(), 2);
    assert!(cut_checks.iter().all(|c| c.ok && c.actual == "1"));
    assert!(String::from_utf8_lossy(&dxf).contains("PCAD_CUT"));
}

#[test]
fn draft_command_refuses_bad_inputs_without_echoing_values() {
    let bad = br#"{"schema_version":"pattern-draft-inputs/0.1","measurements_mm":{"seat":918273}}"#;
    let e = draft(&source(), bad, CREATED).err().unwrap();
    assert!(!e.contains("918273"), "{e}");
    assert!(draft(
        b"\xff\xfe",
        &std::fs::read(dir().join("inputs_book_example.json")).unwrap(),
        CREATED
    )
    .is_err());
}
