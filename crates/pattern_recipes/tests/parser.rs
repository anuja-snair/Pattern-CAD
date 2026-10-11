//! P1-025 parser, type checker and evaluator tests.
#![allow(clippy::float_cmp)] // exact literal values are asserted deliberately

use pattern_recipes::*;
use std::collections::BTreeMap;

const OK: &str = "
# synthetic test recipe
recipe demo version 2
garment trouser
input synthetic_girth_a
let offset = (synthetic_girth_a - 800mm) * 0.3
let ratio = synthetic_girth_a / 800mm
assert synthetic_girth_a > 100mm
step s1: move front.waist_side by (-offset, 0mm) translate_adjacent
step s2: move back.waist_side by (offset * ratio, -1.5mm)
";

fn parse(src: &str) -> Result<Recipe, ParseError> {
    parse_recipe(src, &RecipeLimits::default())
}

fn inputs(v: f64) -> BTreeMap<String, f64> {
    BTreeMap::from([("synthetic_girth_a".to_string(), v)])
}

#[test]
fn parses_and_evaluates() {
    let r = parse(OK).unwrap();
    assert_eq!(
        (r.name.as_str(), r.version, r.garment.as_str()),
        ("demo", 2, "trouser")
    );
    assert_eq!(r.lets[1].unit, Unit::Scalar);
    let steps = evaluate(&r, &inputs(900.0)).unwrap();
    assert!((steps[0].dx_mm + 30.0).abs() < 1e-9);
    assert_eq!(steps[0].policy, Policy::TranslateAdjacent);
    assert!((steps[1].dx_mm - 30.0 * 900.0 / 800.0).abs() < 1e-9);
    assert_eq!(steps[1].dy_mm, -1.5);
    assert_eq!(steps[1].policy, Policy::Keep);
}

#[test]
fn evaluation_is_bitwise_deterministic() {
    let r = parse(OK).unwrap();
    let a = evaluate(&r, &inputs(913.7)).unwrap();
    let b = evaluate(&r, &inputs(913.7)).unwrap();
    assert_eq!(a, b);
}

#[test]
fn unit_errors_are_rejected() {
    for (bad, why) in [
        (
            "let x = synthetic_girth_a * synthetic_girth_a",
            "length × length",
        ),
        ("let x = synthetic_girth_a + 1", "length and a scalar"),
        ("let x = 2 / synthetic_girth_a", "scalar ÷ length"),
        ("step s: move front.a by (1, 0mm)", "must be lengths"),
        ("assert synthetic_girth_a > 3", "compares a length"),
    ] {
        let src = format!("recipe r version 1\ngarment trouser\ninput synthetic_girth_a\n{bad}\nstep z: move f.a by (0mm, 0mm)\n");
        let e = parse(&src).unwrap_err();
        assert!(e.message.contains(why), "{bad}: {e}");
        assert_eq!(e.line, 4);
    }
}

#[test]
fn names_must_be_declared_before_use_and_unique() {
    let e = parse("recipe r version 1\ngarment trouser\nlet a = b\nstep s: move f.a by (0mm,0mm)")
        .unwrap_err();
    assert!(e.message.contains("not a declared input"));
    let e = parse(
        "recipe r version 1\ngarment trouser\ninput m_a\ninput m_a\nstep s: move f.a by (0mm,0mm)",
    )
    .unwrap_err();
    assert!(e.message.contains("already defined"));
    let e = parse("recipe r version 1\ngarment trouser\nstep s: move f.a by (0mm,0mm)\nstep s: move f.b by (0mm,0mm)").unwrap_err();
    assert!(e.message.contains("duplicate step"));
    let e = parse("recipe r version 1\ngarment trouser\nstep s: move f.a by (0mm,0mm)\nstep t: move f.a by (1mm,0mm)").unwrap_err();
    assert!(e.message.contains("at most one step"));
}

#[test]
fn hostile_and_free_form_input_is_rejected() {
    for bad in [
        "exec(\"rm -rf /\")",
        "import os",
        "let x = system_call(1)",
        "step s: move f.a by (1in, 0mm)",
        "let x = 1e400",
        "let x = 5 % 2",
        "let x = \"text\"",
        "for i in range",
        "step s: delete f.a",
        "step s: move f.a by (0mm,0mm) rotate",
    ] {
        let src = format!("recipe r version 1\ngarment trouser\n{bad}\n");
        assert!(parse(&src).is_err(), "accepted: {bad}");
    }
}

#[test]
fn budgets_are_enforced() {
    let deep = format!(
        "recipe r version 1\ngarment trouser\nlet x = {}1{}\nstep s: move f.a by (0mm,0mm)",
        "(".repeat(100),
        ")".repeat(100)
    );
    assert!(parse(&deep).unwrap_err().message.contains("nesting"));
    let big = "#".repeat(70 * 1024);
    assert!(parse(&big).unwrap_err().message.contains("size budget"));
    let tight = RecipeLimits {
        max_statements: 2,
        ..RecipeLimits::default()
    };
    let many = "recipe r version 1\ngarment trouser\ninput m_a\ninput m_b\ninput m_c\nstep s: move f.a by (0mm,0mm)";
    assert!(parse_recipe(many, &tight)
        .unwrap_err()
        .message
        .contains("statement budget"));
}

#[test]
fn header_and_steps_required() {
    assert!(parse("garment trouser\nrecipe r version 1").is_err());
    assert!(parse("recipe r version 0\ngarment trouser\nstep s: move f.a by (0mm,0mm)").is_err());
    assert!(parse("recipe r version 1\ngarment trouser\ninput m_a")
        .unwrap_err()
        .message
        .contains("no steps"));
}

#[test]
fn evaluation_errors() {
    let r = parse(OK).unwrap();
    assert_eq!(
        evaluate(&r, &BTreeMap::new()),
        Err(EvalError::MissingInput("synthetic_girth_a".into()))
    );
    assert!(matches!(
        evaluate(&r, &inputs(50.0)),
        Err(EvalError::AssertFailed { line: 8 })
    ));
    let div = parse("recipe r version 1\ngarment trouser\ninput m_a\nlet z = m_a / (1 - 1)\nstep s: move f.a by (z, 0mm)").unwrap();
    assert!(matches!(
        evaluate(&div, &BTreeMap::from([("m_a".to_string(), 5.0)])),
        Err(EvalError::DivisionByZero { .. })
    ));
}
