use pattern_domain::ToleranceProfile;
use pattern_interchange::*;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn golden(rel: &str, bytes: &[u8]) {
    let path = root().join(rel);
    if std::env::var("UPDATE_GOLDEN").as_deref() == Ok("1") {
        std::fs::write(&path, bytes).unwrap();
    }
    let have = std::fs::read(&path).unwrap_or_default();
    assert!(
        have == bytes,
        "{rel} is stale; regenerate with UPDATE_GOLDEN=1"
    );
}

#[test]
fn mock_trouser_round_trip_preserves_names_and_semantics() {
    let project = pattern_mtm::synthetic::mock_trouser_base();
    let tol = ToleranceProfile::synthetic_dev();
    let (bytes, rt) = round_trip(&project, &tol, &pcad_neutral()).unwrap();
    let failed: Vec<_> = rt.checks.iter().filter(|c| !c.ok).collect();
    assert!(rt.passed, "{failed:#?}");
    // M1-054 blocking regression: piece names survive the round trip.
    for p in &project.pieces {
        assert!(rt.checks.iter().any(|c| c.piece_code == p.piece_code
            && c.check == "piece_name"
            && c.ok
            && c.actual == p.name));
    }
    let r = &rt.export;
    assert_eq!(r.piece_count, 2);
    assert_eq!(r.restriction_labels, vec!["SYNTHETIC_NOT_FOR_PRODUCTION"]);
    assert!(r
        .losses
        .iter()
        .any(|l| l.classification == LossClass::Unsupported && l.feature == "anchor identities"));
    assert_eq!(r.sha256.len(), 64);
    // Deterministic bytes and report (golden).
    let (again, _) = export_dxf(&project, &tol, &pcad_neutral()).unwrap();
    assert_eq!(bytes, again);
    golden("fixtures/interchange/mock_trouser_pcad_neutral.dxf", &bytes);
    let mut report = serde_json::to_value(&rt).unwrap();
    report["export"]["engine_version"] = "<engine>".into();
    golden(
        "fixtures/interchange/mock_trouser_round_trip.json",
        (serde_json::to_string_pretty(&report).unwrap() + "\n").as_bytes(),
    );
}

#[test]
fn export_requires_a_production_candidate() {
    let mut project = pattern_mtm::synthetic::mock_trouser_base();
    // Break the perimeter: drop one segment from the loop.
    project.pieces[0].sew_perimeter.segment_ids.pop();
    let e = export_dxf(
        &project,
        &ToleranceProfile::synthetic_dev(),
        &pcad_neutral(),
    )
    .unwrap_err();
    assert!(
        matches!(e, ExportError::NotProductionCandidate(ref f) if !f.is_empty()),
        "{e}"
    );
}

#[test]
fn control_characters_in_names_are_reported_as_transformed() {
    let mut project = pattern_mtm::synthetic::mock_trouser_base();
    project.pieces[0].name = "Front\nleg".into();
    let (_, rt) = round_trip(
        &project,
        &ToleranceProfile::synthetic_dev(),
        &pcad_neutral(),
    )
    .unwrap();
    assert!(rt
        .export
        .losses
        .iter()
        .any(|l| l.feature == "piece name" && l.classification == LossClass::Transformed));
    assert!(rt.passed, "the cleaned name is what round-trips");
}
