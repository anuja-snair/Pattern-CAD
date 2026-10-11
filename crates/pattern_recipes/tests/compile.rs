//! P1-026: compile the synthetic recipe to typed commands and execute them.

use pattern_commands::{CommandKind, Engine};
use pattern_domain::{DeterministicIdSource, PatternProject, ToleranceProfile};
use pattern_mtm::synthetic;
use pattern_recipes::*;
use pattern_validation::{validate_project, ValidationLevel};
use std::collections::BTreeMap;

fn recipe() -> Recipe {
    parse_recipe(MOCK_TROUSER_RECIPE, &RecipeLimits::default()).unwrap()
}

fn inputs(a: f64, b: f64, l: f64) -> BTreeMap<String, f64> {
    BTreeMap::from([
        ("synthetic_girth_a".to_string(), a),
        ("synthetic_girth_b".to_string(), b),
        ("synthetic_length_a".to_string(), l),
    ])
}

fn generate(values: &BTreeMap<String, f64>) -> (PatternProject, Vec<CompiledStep>) {
    let base = synthetic::mock_trouser_base();
    let steps = evaluate(&recipe(), values).unwrap();
    let compiled = compile(
        &steps,
        &base,
        &mut DeterministicIdSource::new("compile-test"),
        synthetic::operator(),
    )
    .unwrap();
    let engine = Engine::new(ToleranceProfile::synthetic_dev());
    let mut p = base;
    for c in &compiled {
        engine.apply(&mut p, &c.command).unwrap();
    }
    (p, compiled)
}

#[test]
fn mock_recipe_parses_with_twelve_allowlisted_moves() {
    let r = recipe();
    assert_eq!(r.name, "mock_trouser_phase1");
    assert_eq!(
        r.inputs,
        [
            "synthetic_girth_a",
            "synthetic_girth_b",
            "synthetic_length_a"
        ]
    );
    assert_eq!(r.steps.len(), 12);
    assert!(MOCK_TROUSER_RECIPE.contains("SYNTHETIC_NOT_FOR_PRODUCTION"));
}

#[test]
fn reference_profile_is_the_identity() {
    // The synthetic profile equals the recipe's reference values → zero deltas.
    let profile = synthetic::body_profile();
    let values: BTreeMap<String, f64> = profile
        .measurements
        .iter()
        .map(|m| (m.code.clone(), m.value_mm))
        .collect();
    let (p, compiled) = generate(&values);
    assert!(compiled.iter().all(|c| c.dx_mm == 0.0 && c.dy_mm == 0.0));
    assert_eq!(p.pieces, synthetic::mock_trouser_base().pieces);
}

#[test]
fn compiles_to_move_anchor_commands_only() {
    let (_, compiled) = generate(&inputs(900.0, 1050.0, 1100.0));
    assert!(compiled
        .iter()
        .all(|c| matches!(c.command.kind, CommandKind::MoveAnchor { .. })));
    let waist = compiled
        .iter()
        .find(|c| c.step_id == "front_waist_side")
        .unwrap();
    assert!((waist.dx_mm + 18.0).abs() < 1e-9);
}

#[test]
fn same_inputs_compile_to_identical_commands() {
    let a = generate(&inputs(912.5, 1031.25, 1080.0));
    let b = generate(&inputs(912.5, 1031.25, 1080.0));
    assert_eq!(
        serde_json::to_vec(&a.0).unwrap(),
        serde_json::to_vec(&b.0).unwrap()
    );
    let ca: Vec<_> =
        a.1.iter()
            .map(|c| serde_json::to_string(&c.command).unwrap())
            .collect();
    let cb: Vec<_> =
        b.1.iter()
            .map(|c| serde_json::to_string(&c.command).unwrap())
            .collect();
    assert_eq!(ca, cb);
}

#[test]
fn output_stays_reviewable_across_the_block_supported_range() {
    let m = synthetic::block_manifest();
    let r = |c: &str| m.supported_measurement_ranges[c];
    let (ga, gb, la) = (
        r("synthetic_girth_a"),
        r("synthetic_girth_b"),
        r("synthetic_length_a"),
    );
    for a in [ga.minimum_mm, ga.maximum_mm] {
        for b in [gb.minimum_mm, gb.maximum_mm] {
            for l in [la.minimum_mm, la.maximum_mm] {
                let (p, _) = generate(&inputs(a, b, l));
                let report = validate_project(&p, &ToleranceProfile::synthetic_dev());
                assert!(
                    report.passes(ValidationLevel::Reviewable),
                    "corner ({a},{b},{l}): {:?}",
                    report.findings
                );
                assert!(!report.passes(ValidationLevel::ProductionReady));
            }
        }
    }
}

#[test]
fn unresolvable_references_fail_compilation() {
    let base = synthetic::mock_trouser_base();
    let bad = |src: &str| {
        let r = parse_recipe(src, &RecipeLimits::default()).unwrap();
        let steps = evaluate(&r, &BTreeMap::new()).unwrap();
        compile(
            &steps,
            &base,
            &mut DeterministicIdSource::new("x"),
            synthetic::operator(),
        )
        .unwrap_err()
    };
    assert!(matches!(
        bad("recipe r version 1\ngarment trouser\nstep s: move sleeve.cuff by (1mm, 0mm)"),
        CompileError::UnknownPiece { .. }
    ));
    assert!(matches!(
        bad("recipe r version 1\ngarment trouser\nstep s: move front.collar_point by (1mm, 0mm)"),
        CompileError::UnknownAnchor { .. }
    ));
}
