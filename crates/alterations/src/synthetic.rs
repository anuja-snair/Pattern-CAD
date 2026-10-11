//! Synthetic Phase 1 operation templates and rules — `SYNTHETIC_NOT_FOR_PRODUCTION`.
//! They exist only to exercise ordering, limits and conflicts; no rule here
//! encodes an alteration a tailor would make.

use crate::*;
use pattern_domain::DeterministicIdSource;

pub const TEMPLATE_CENTRE_SHIFT: &str = "\
# SYNTHETIC_NOT_FOR_PRODUCTION: test template, no tailoring meaning
recipe synthetic_centre_shift version 1
garment trouser
input shift
step front_centre: move front.waist_centre by (shift, 0mm)
step back_centre: move back.waist_centre by (shift, 0mm)
";

pub const TEMPLATE_HEM_SHIFT: &str = "\
# SYNTHETIC_NOT_FOR_PRODUCTION: test template, no tailoring meaning
recipe synthetic_hem_shift version 1
garment trouser
input drop
step front_side_hem: move front.side_hem by (0mm, -drop)
step front_inseam_hem: move front.inseam_hem by (0mm, -drop)
";

pub fn rule_ids() -> (RuleId, RuleId, RuleId) {
    let mut ids = DeterministicIdSource::new("synthetic-rules");
    (
        RuleId::generate(&mut ids),
        RuleId::generate(&mut ids),
        RuleId::generate(&mut ids),
    )
}

fn rule(
    id: RuleId,
    template: &str,
    input: &str,
    phase: u8,
    priority: i32,
    pieces: &[&str],
) -> AlterationRuleManifest {
    let mut ids = DeterministicIdSource::new(&format!("rule-rev-{id}"));
    AlterationRuleManifest {
        rule_id: id,
        revision_id: RevisionId::generate(&mut ids),
        schema_version: ALTERATION_RULE_SCHEMA_VERSION.into(),
        garment_family: "trouser".into(),
        compatible_method_ids: vec!["synthetic_mock_method".into()],
        trigger: serde_json::Map::from_iter([(
            "kind".to_string(),
            serde_json::Value::from("plan_selected"),
        )]),
        required_inputs: vec![input.into()],
        preconditions: vec![],
        contraindications: vec![],
        operation_template_id: template.into(),
        phase,
        priority,
        depends_on_rule_ids: vec![],
        conflicts_with_rule_ids: vec![],
        affected_piece_codes: pieces.iter().map(|p| (*p).to_owned()).collect(),
        affected_pom_codes: vec![],
        maximum_adjustment_mm: Some(15.0),
        status: RuleStatus::Candidate,
        approved_by: ActorId::generate(&mut DeterministicIdSource::new("mock-trouser-operator")),
        evidence_refs: vec![],
        restriction_labels: vec![RestrictionLabel::SyntheticNotForProduction],
    }
}

/// Catalogue with: centre shift (phase 3), hem shift (phase 3, depends on
/// centre shift), and an alternative centre shift that conflicts with the first.
pub fn catalogue() -> RuleCatalogue {
    let (centre, hem, alt) = rule_ids();
    let mut c = RuleCatalogue::default();
    c.add_template("synthetic_centre_shift", TEMPLATE_CENTRE_SHIFT)
        .expect("template");
    c.add_template("synthetic_hem_shift", TEMPLATE_HEM_SHIFT)
        .expect("template");
    let mut a = rule(
        centre,
        "synthetic_centre_shift",
        "shift",
        3,
        10,
        &["front", "back"],
    );
    a.conflicts_with_rule_ids = vec![alt];
    let mut b = rule(hem, "synthetic_hem_shift", "drop", 3, 20, &["front"]);
    b.depends_on_rule_ids = vec![centre];
    let mut x = rule(
        alt,
        "synthetic_centre_shift",
        "shift",
        3,
        5,
        &["front", "back"],
    );
    x.conflicts_with_rule_ids = vec![centre];
    for r in [a, b, x] {
        c.add_rule(r).expect("synthetic rule");
    }
    c
}
