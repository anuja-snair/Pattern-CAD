//! P1-030: deterministic trouser generation vertical slice.

use pattern_domain::{DeterministicIdSource, ToleranceRegistry};
use pattern_generation::fixture::{deterministic_plan, SyntheticWorld, FIXTURE_CREATED_AT};
use pattern_generation::*;
use pattern_mtm::synthetic;
use pattern_pattx::{open_bytes, sha256_hex, ReadLimits};
use pattern_validation::ValidationLevel;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");

fn run(plan: &PatternGenerationPlan) -> Result<GenerationOutput, GenerationError> {
    run_with(plan, &synthetic::body_profile(), &synthetic::style_spec())
}

fn run_with(
    plan: &PatternGenerationPlan,
    body: &pattern_mtm::BodyProfile,
    style: &pattern_mtm::StyleSpec,
) -> Result<GenerationOutput, GenerationError> {
    let world = SyntheticWorld::new();
    let out = OutputIds::generate(&mut DeterministicIdSource::new("mock-trouser-output"));
    generate(
        plan,
        body,
        style,
        &world.catalogues(),
        out,
        &mut DeterministicIdSource::new("mock-trouser-commands"),
        synthetic::operator(),
        FIXTURE_CREATED_AT,
    )
}

fn publish(rel: &str, bytes: &[u8]) {
    let path = format!("{DIR}/{rel}");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
    }
    assert!(
        std::fs::read(&path).unwrap_or_default() == bytes,
        "fixture drift: {rel}"
    );
}

fn json(v: &impl serde::Serialize) -> Vec<u8> {
    let mut s = serde_json::to_vec_pretty(v).unwrap();
    s.push(b'\n');
    s
}

fn issues(plan: &PatternGenerationPlan) -> Vec<String> {
    match run(plan) {
        Err(GenerationError::InvalidPlan(r)) => r
            .errors
            .iter()
            .chain(&r.clarifications)
            .map(|i| i.rule_id.clone())
            .collect(),
        Err(e) => vec![e.to_string()],
        Ok(_) => vec![],
    }
}

#[test]
fn end_to_end_generation_reaches_review_required_only() {
    let out = run(&deterministic_plan()).unwrap();
    let r = &out.report;
    assert_eq!(r.status, ReportStatus::ReviewRequired);
    assert_eq!(r.applied_steps.len(), 14, "12 recipe moves + 2 rule moves");
    assert!(r.applied_steps[..12]
        .iter()
        .all(|s| s.source_ref.starts_with("recipe:")));
    assert!(r.applied_steps[12..]
        .iter()
        .all(|s| s.source_ref.starts_with("rule:")));
    assert!(r
        .restriction_labels
        .iter()
        .any(|l| l.to_string() == "SYNTHETIC_NOT_FOR_PRODUCTION"));
    assert!(out.validation.passes(ValidationLevel::ProductionCandidate));
    assert!(!out.validation.passes(ValidationLevel::ProductionReady));
    // The rule's 4 mm centre shift is visible in the before/after POMs.
    let last = r.applied_steps.last().unwrap();
    let key = "synthetic_back_waist_width";
    assert!((last.after_pom[key] - last.before_pom[key]).abs() > 1.0);
    // Provenance names every input revision.
    let plan = deterministic_plan();
    assert!(out
        .project
        .provenance
        .input_revisions
        .contains(&plan.body_profile_revision_id));
    assert!(out
        .project
        .provenance
        .input_revisions
        .contains(&plan.alterations[0].rule.revision_id));
}

#[test]
fn output_package_opens_and_carries_plan_and_report() {
    let out = run(&deterministic_plan()).unwrap();
    let opened = open_bytes(
        &out.pattx,
        &ReadLimits::default(),
        &ToleranceRegistry::with_builtin(),
    )
    .unwrap();
    assert_eq!(opened.project, out.project);
    let report: PatternGenerationReport =
        serde_json::from_value(opened.extras.generation_report.unwrap()).unwrap();
    assert_eq!(report, out.report);
    let plan: PatternGenerationPlan =
        serde_json::from_value(opened.extras.generation_plan.unwrap()).unwrap();
    assert_eq!(plan, deterministic_plan());
}

#[test]
fn same_inputs_and_versions_give_identical_bytes() {
    let a = run(&deterministic_plan()).unwrap();
    let b = run(&deterministic_plan()).unwrap();
    assert_eq!(a.pattx, b.pattx);
    assert_eq!(json(&a.report), json(&b.report));
    println!("generated pattx sha256={}", sha256_hex(&a.pattx));
    publish(
        "mock_trouser/generation/plan.json",
        &json(&deterministic_plan()),
    );
    publish("mock_trouser/generation/report.json", &json(&a.report));
    publish("mock_trouser/generation/output.pattx", &a.pattx);
    publish(
        "contracts/pattern-generation-plan/valid/mock_trouser_plan.json",
        &json(&deterministic_plan()),
    );
    publish(
        "contracts/pattern-generation-report/valid/mock_trouser_report.json",
        &json(&a.report),
    );
}

#[test]
fn plan_validation_rejects_bad_references_and_parameters() {
    let mut p = deterministic_plan();
    p.block.revision_id = p.body_profile_revision_id;
    assert_eq!(issues(&p), ["M2.PLAN.BLOCK_UNKNOWN"]);

    let mut p = deterministic_plan();
    p.body_profile_revision_id = p.style_spec_revision_id;
    assert!(issues(&p).contains(&"M2.PLAN.BODY_REVISION".to_string()));

    let mut p = deterministic_plan();
    p.alterations[0]
        .parameters
        .insert("shift".into(), serde_json::json!(40.0));
    assert!(issues(&p).contains(&"M2.PLAN.RULE_PARAMETERS".to_string()));

    let mut p = deterministic_plan();
    let (_, _, alt) = pattern_alterations::synthetic::rule_ids();
    let alt_rule = SyntheticWorld::new().rules.get(alt).unwrap().clone();
    let mut extra = p.alterations[0].clone();
    extra.rule = RuleRefJson {
        id: alt_rule.rule_id,
        revision_id: alt_rule.revision_id,
    };
    p.alterations.push(extra);
    assert!(issues(&p).contains(&"M2.PLAN.RULES".to_string()));

    let mut p = deterministic_plan();
    p.recipe.revision_id = p.block.revision_id;
    let i = issues(&p);
    assert!(
        i.contains(&"M2.PLAN.RECIPE_MISMATCH".to_string())
            && i.contains(&"M2.PLAN.RECIPE_UNKNOWN".to_string())
    );
}

#[test]
fn unconfirmed_or_out_of_range_inputs_stop_before_geometry() {
    let mut body = synthetic::body_profile();
    body.measurements[0].source.kind = pattern_mtm::SourceKind::ImageEstimate;
    body.measurements[0].source.confirmed_by = None;
    match run_with(&deterministic_plan(), &body, &synthetic::style_spec()) {
        Err(GenerationError::InvalidPlan(r)) => assert!(r
            .clarifications
            .iter()
            .any(|i| i.rule_id == "M2.BODY.UNCONFIRMED")),
        other => panic!("expected clarification, got {other:?}"),
    }
    let mut body = synthetic::body_profile();
    body.measurements[0].value_mm = 1500.0;
    body.measurements[0].original_value = Some(pattern_mtm::OriginalValue::Number(150.0));
    match run_with(&deterministic_plan(), &body, &synthetic::style_spec()) {
        Err(GenerationError::InvalidPlan(r)) => assert!(r
            .errors
            .iter()
            .any(|i| i.rule_id == "M2.BLOCK.OUT_OF_RANGE")),
        other => panic!("expected out-of-range, got {other:?}"),
    }
    let mut style = synthetic::style_spec();
    style.attributes[1].value = pattern_mtm::StyleValue::Text("slim".into());
    match run_with(&deterministic_plan(), &synthetic::body_profile(), &style) {
        Err(GenerationError::InvalidPlan(r)) => {
            assert!(r.errors.iter().any(|i| i.rule_id == "M2.PLAN.FIT_CATEGORY"))
        }
        other => panic!("expected fit mismatch, got {other:?}"),
    }
}

#[test]
fn ai_plan_with_coordinates_cannot_even_be_parsed() {
    let raw = std::fs::read(format!(
        "{DIR}/mock_trouser/invalid/plan_with_coordinates.json"
    ))
    .unwrap();
    assert!(serde_json::from_slice::<PatternGenerationPlan>(&raw).is_err());
    let mut v = serde_json::to_value(deterministic_plan()).unwrap();
    v["formula"] = "waist / 4 + 2".into();
    assert!(serde_json::from_value::<PatternGenerationPlan>(v).is_err());
}
