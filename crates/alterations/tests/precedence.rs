//! P1-027 tests.

use pattern_alterations::synthetic::{self, rule_ids};
use pattern_alterations::*;
use pattern_domain::{DeterministicIdSource, RuleId};

const METHOD: &str = "synthetic_mock_method";

fn params(name: &str, v: f64) -> Parameters {
    Parameters::from([(name.to_string(), serde_json::json!(v))])
}

#[test]
fn orders_by_phase_priority_and_dependencies() {
    let c = synthetic::catalogue();
    let (centre, hem, _) = rule_ids();
    let order = order_rules(&c, &[hem, centre], METHOD).unwrap();
    assert_eq!(
        order.iter().map(|r| r.rule_id).collect::<Vec<_>>(),
        vec![centre, hem]
    );
}

#[test]
fn conflicts_are_explained_not_resolved() {
    let c = synthetic::catalogue();
    let (centre, _, alt) = rule_ids();
    let e = order_rules(&c, &[centre, alt], METHOD).unwrap_err();
    assert!(matches!(e, RuleError::Conflict { .. }));
    assert!(e.to_string().contains("choose one explicitly"));
}

#[test]
fn missing_dependency_unknown_duplicate_and_method() {
    let c = synthetic::catalogue();
    let (centre, hem, _) = rule_ids();
    assert!(matches!(
        order_rules(&c, &[hem], METHOD),
        Err(RuleError::MissingDependency { .. })
    ));
    let ghost = RuleId::generate(&mut DeterministicIdSource::new("ghost"));
    assert!(matches!(
        order_rules(&c, &[ghost], METHOD),
        Err(RuleError::UnknownRule(_))
    ));
    assert!(matches!(
        order_rules(&c, &[centre, centre], METHOD),
        Err(RuleError::Duplicate(_))
    ));
    assert!(matches!(
        order_rules(&c, &[centre], "other_method"),
        Err(RuleError::IncompatibleMethod { .. })
    ));
}

#[test]
fn dependency_ordered_after_dependant_is_an_error() {
    let mut c = synthetic::catalogue();
    let (centre, hem, _) = rule_ids();
    // Re-register variants under new IDs where the dependency has a later priority.
    let mut dep = c.get(centre).unwrap().clone();
    let mut user = c.get(hem).unwrap().clone();
    let mut ids = DeterministicIdSource::new("order");
    dep.rule_id = RuleId::generate(&mut ids);
    dep.conflicts_with_rule_ids.clear();
    dep.priority = 99;
    user.rule_id = RuleId::generate(&mut ids);
    user.depends_on_rule_ids = vec![dep.rule_id];
    user.priority = 1;
    c.add_rule(dep.clone()).unwrap();
    c.add_rule(user.clone()).unwrap();
    assert!(matches!(
        order_rules(&c, &[dep.rule_id, user.rule_id], METHOD),
        Err(RuleError::OrderViolation { .. })
    ));
}

#[test]
fn disabled_and_draft_rules_are_not_usable() {
    let mut c = synthetic::catalogue();
    let (centre, _, _) = rule_ids();
    let mut r = c.get(centre).unwrap().clone();
    r.rule_id = RuleId::generate(&mut DeterministicIdSource::new("disabled"));
    r.conflicts_with_rule_ids.clear();
    r.status = RuleStatus::Disabled;
    c.add_rule(r.clone()).unwrap();
    assert!(matches!(
        order_rules(&c, &[r.rule_id], METHOD),
        Err(RuleError::NotUsable { .. })
    ));
}

#[test]
fn rule_validation_on_registration() {
    let mut c = synthetic::catalogue();
    let (centre, _, _) = rule_ids();
    let base = c.get(centre).unwrap().clone();
    let try_add = |c: &mut RuleCatalogue, f: &dyn Fn(&mut AlterationRuleManifest)| {
        let mut r = base.clone();
        r.rule_id = RuleId::generate(&mut DeterministicIdSource::new(&format!("v{}", r.priority)));
        r.conflicts_with_rule_ids.clear();
        f(&mut r);
        c.add_rule(r)
    };
    assert!(try_add(&mut c, &|r| r.status = RuleStatus::Approved)
        .unwrap_err()
        .to_string()
        .contains("synthetic"));
    assert!(try_add(&mut c, &|r| r.phase = 10).is_err());
    assert!(try_add(&mut c, &|r| r.operation_template_id = "free_form".into()).is_err());
    assert!(try_add(&mut c, &|r| r.required_inputs = vec!["other".into()]).is_err());
    assert!(try_add(&mut c, &|r| r.affected_piece_codes = vec!["front".into()]).is_err());
    assert!(try_add(&mut c, &|r| r.maximum_adjustment_mm = Some(f64::NAN)).is_err());
    // Changing an existing revision is refused.
    let mut changed = base.clone();
    changed.priority = 77;
    assert!(matches!(c.add_rule(changed), Err(RuleError::Immutable(_))));
}

#[test]
fn evaluation_enforces_parameters_and_maximum() {
    let c = synthetic::catalogue();
    let (centre, _, _) = rule_ids();
    let r = c.get(centre).unwrap();
    let steps = evaluate_rule(&c, r, &params("shift", 6.0)).unwrap();
    assert_eq!(steps.len(), 2);
    let e = evaluate_rule(&c, r, &params("shift", 40.0)).unwrap_err();
    assert!(matches!(e, RuleError::AdjustmentExceeded { .. }));
    assert!(e.to_string().contains("escalate"));
    assert!(matches!(
        evaluate_rule(&c, r, &Parameters::new()),
        Err(RuleError::Parameter { .. })
    ));
    let mut bad = params("shift", 1.0);
    bad.insert("formula".into(), serde_json::json!("x*2"));
    assert!(matches!(
        evaluate_rule(&c, r, &bad),
        Err(RuleError::Parameter { .. })
    ));
    assert!(matches!(
        evaluate_rule(
            &c,
            r,
            &Parameters::from([("shift".into(), serde_json::json!("6mm"))])
        ),
        Err(RuleError::Parameter { .. })
    ));
}

#[test]
fn manifest_round_trips_as_json() {
    let c = synthetic::catalogue();
    let (centre, _, _) = rule_ids();
    let r = c.get(centre).unwrap();
    let back: AlterationRuleManifest =
        serde_json::from_str(&serde_json::to_string(r).unwrap()).unwrap();
    assert_eq!(&back, r);
}

#[test]
fn synthetic_rule_matches_contract_fixture() {
    let c = synthetic::catalogue();
    let (centre, _, _) = rule_ids();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/contracts/alteration-rule-manifest/valid/synthetic_centre_shift.json"
    );
    let mut text = serde_json::to_string_pretty(c.get(centre).unwrap()).unwrap();
    text.push('\n');
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), text);
}
