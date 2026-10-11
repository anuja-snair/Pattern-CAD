use pattern_cli::{synthetic_package, verify};
use pattern_domain::{ProjectId, RevisionId, TenantId};

fn ids() -> (TenantId, ProjectId, RevisionId, RevisionId) {
    (
        "0b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01".parse().unwrap(),
        "1b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01".parse().unwrap(),
        "2b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01".parse().unwrap(),
        "3b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01".parse().unwrap(),
    )
}

#[test]
fn synthetic_package_verifies_with_its_identity_and_label() {
    let (t, p, r, q) = ids();
    let bytes = synthetic_package(t, p, r, Some(q), "2026-10-11T00:00:00Z").unwrap();
    let out = verify(&bytes);
    assert!(out.ok, "{:?}", out.error);
    let s = out.package.unwrap();
    assert_eq!(s.tenant_id, t.to_string());
    assert_eq!(s.project_id, p.to_string());
    assert_eq!(s.revision_id, r.to_string());
    assert_eq!(s.parent_revision_id, Some(q.to_string()));
    assert_eq!(s.restriction_labels, vec!["SYNTHETIC_NOT_FOR_PRODUCTION"]);
    assert_eq!(s.tolerance_profile, "SYNTHETIC_DEV@1");
    assert!(
        s.production.candidate && s.production.poms.len() == 10 && s.production.seams.len() == 2
    );
}

#[test]
fn deterministic_and_rejects_tampering() {
    let (t, p, r, _) = ids();
    let a = synthetic_package(t, p, r, None, "2026-10-11T00:00:00Z").unwrap();
    assert_eq!(
        a,
        synthetic_package(t, p, r, None, "2026-10-11T00:00:00Z").unwrap()
    );
    // Flip one byte inside the last stored entry's data.
    let mut bad = a.clone();
    let i = bad.len() / 2;
    bad[i] ^= 0x01;
    let out = verify(&bad);
    assert!(!out.ok && out.package.is_none());
    assert!(!verify(b"not a zip").ok);
}

#[test]
fn checked_in_fixture_verifies() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/mock_trouser/mock_trouser_phase1.pattx"
    ))
    .unwrap();
    assert!(verify(&bytes).ok);
}

#[test]
fn module2_accepts_the_deterministic_plan_and_rejects_a_fabricated_block() {
    let plan = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/mock_trouser/generation/plan.json"
    ))
    .unwrap();
    let ok = pattern_cli::validate_plan_synthetic(&plan);
    assert!(ok.valid, "{ok:?}");
    let mut v: serde_json::Value = serde_json::from_slice(&plan).unwrap();
    v["block"]["id"] = "11111111-1111-4111-8111-111111111111".into();
    let bad = pattern_cli::validate_plan_synthetic(&serde_json::to_vec(&v).unwrap());
    assert!(!bad.valid && !bad.errors.is_empty());
    v["x"] = 1.into();
    let unknown = pattern_cli::validate_plan_synthetic(&serde_json::to_vec(&v).unwrap());
    assert!(unknown.parse_error.is_some());
}

#[test]
fn dxf_export_and_inspect_round_trip_the_fixture() {
    let pattx = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/mock_trouser/mock_trouser_phase1.pattx"
    ))
    .unwrap();
    let (dxf, report) = pattern_cli::dxf_export(&pattx).unwrap();
    assert!(report.passed);
    let r = pattern_cli::dxf_inspect(&dxf, None).unwrap();
    assert!(r.importable && r.pieces.len() == 2);
    assert!(pattern_cli::dxf_inspect(b"garbage", None).is_err());
}
