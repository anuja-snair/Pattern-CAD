use pattern_domain::ToleranceProfile;
use pattern_generation::{phase1_catalogues, production_report, Assessment};
use pattern_mtm::authority::Authority;
use pattern_validation::ValidationLevel;

#[test]
fn mock_trouser_is_a_geometry_candidate_with_unassessed_values() {
    let p = pattern_mtm::synthetic::mock_trouser_base();
    let tol = ToleranceProfile::synthetic_dev();
    let (poms, seams) = phase1_catalogues(&p);
    let r = production_report(&p, &tol, &poms, &seams);
    assert_eq!(r.achieved_level, ValidationLevel::ProductionCandidate);
    assert!(r.candidate && r.blocking.is_empty(), "{:?}", r.blocking);
    assert_eq!(r.poms.len(), 10);
    assert!(r
        .poms
        .iter()
        .all(|x| x.assessment == Assessment::NotAssessed && x.value_mm.is_some()));
    assert_eq!(r.seams.len(), 2);
    assert!(r
        .seams
        .iter()
        .all(|s| s.difference_mm.is_some() && s.a_notches == s.b_notches));
    assert!(
        r.warnings.iter().any(|w| w.contains("SME-0004"))
            && r.warnings.iter().any(|w| w.contains("SYNTHETIC"))
    );
}

#[test]
fn unmatched_notch_and_broken_geometry_block() {
    let tol = ToleranceProfile::synthetic_dev();
    let mut p = pattern_mtm::synthetic::mock_trouser_base();
    let back = p
        .pieces
        .iter_mut()
        .find(|x| x.piece_code == "back")
        .unwrap();
    back.features
        .retain(|f| f.semantic_code != "side_knee_notch");
    let (poms, seams) = phase1_catalogues(&p);
    let r = production_report(&p, &tol, &poms, &seams);
    assert!(
        !r.candidate
            && r.blocking
                .iter()
                .any(|b| b.contains("synthetic_outseam: unmatched notches")),
        "{:?}",
        r.blocking
    );

    let mut q = pattern_mtm::synthetic::mock_trouser_base();
    q.pieces[0].sew_perimeter.segment_ids.pop();
    let r = production_report(&q, &tol, &poms, &seams);
    assert!(!r.candidate && r.achieved_level < ValidationLevel::ProductionCandidate);
}

#[test]
fn sme_targets_are_assessed_and_others_never_invented() {
    let tol = ToleranceProfile::synthetic_dev();
    let p = pattern_mtm::synthetic::mock_trouser_base();
    let (mut poms, seams) = phase1_catalogues(&p);
    let measured = production_report(&p, &tol, &poms, &seams).poms[0]
        .value_mm
        .unwrap();
    // An SME-approved target within tolerance passes; one outside blocks.
    poms[0].authority = Authority::SmeApproved;
    poms[0].expected_mm = Some(measured + 1.0);
    poms[0].tolerance_mm = Some(2.0);
    assert_eq!(
        production_report(&p, &tol, &poms, &seams).poms[0].assessment,
        Assessment::Within
    );
    poms[0].tolerance_mm = Some(0.5);
    let r = production_report(&p, &tol, &poms, &seams);
    assert_eq!(r.poms[0].assessment, Assessment::Outside);
    assert!(!r.candidate);
    // A non-SME target is refused by the POM service (authority) → measurement fails, blocks.
    poms[0].authority = Authority::Candidate;
    assert_eq!(
        production_report(&p, &tol, &poms, &seams).poms[0].assessment,
        Assessment::Failed
    );
    // Non-synthetic projects have no Phase 1 catalogue: reported, not silently passed.
    let mut real = p.clone();
    real.provenance.restriction_labels.clear();
    for pc in &mut real.pieces {
        pc.provenance.restriction_labels.clear();
    }
    let (rp, rs) = phase1_catalogues(&real);
    let r = production_report(&real, &tol, &rp, &rs);
    assert!(rp.is_empty() && r.warnings.iter().any(|w| w.contains("no POM catalogue")));
}

#[test]
fn mock_trouser_production_report_golden() {
    let p = pattern_mtm::synthetic::mock_trouser_base();
    let (poms, seams) = phase1_catalogues(&p);
    let r = production_report(&p, &ToleranceProfile::synthetic_dev(), &poms, &seams);
    let mut v = serde_json::to_value(&r).unwrap();
    v["engine_version"] = "<engine>".into();
    let text = serde_json::to_string_pretty(&v).unwrap() + "\n";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/mock_trouser/production_report.json");
    if std::env::var("UPDATE_GOLDEN").as_deref() == Ok("1") {
        std::fs::write(&path, &text).unwrap();
    }
    let have = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert_eq!(
        have, text,
        "production_report.json is stale; regenerate with UPDATE_GOLDEN=1"
    );
}
