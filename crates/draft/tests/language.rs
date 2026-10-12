//! Draft language: constructions, dimension checks, references, inputs and budgets.
//! All drafts here are synthetic geometry tests with no tailoring meaning.

use pattern_draft::{evaluate, parse, run, DraftError, DraftInputs, Identity, INPUTS_SCHEMA};
use std::collections::BTreeMap;

const HEAD: &str = "draft test_draft version 1\ngarment test_family\nstatus internal_prototype\n";
const SQUARE: &str = "piece panel \"Panel\" quantity 1 mirror none\n  line a b\n  line b c\n  line c d\n  line d a\n  grain a d fixed\nend\n";

fn inputs(m: &[(&str, f64)], p: &[(&str, f64)]) -> DraftInputs {
    DraftInputs {
        schema_version: INPUTS_SCHEMA.into(),
        measurements_mm: m.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        params_mm: p.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    }
}

fn square(extra: &str) -> String {
    format!(
        "{HEAD}input w\npoint a = origin\npoint b = a right w\npoint c = b up w\npoint d = a up w\n{extra}{SQUARE}"
    )
}

fn points(src: &str, inp: &DraftInputs) -> BTreeMap<String, (f64, f64)> {
    let d = parse(src).unwrap();
    evaluate(&d, inp, &pattern_domain::ToleranceProfile::synthetic_dev())
        .unwrap()
        .points
        .into_iter()
        .map(|(n, p)| (n, (p.x, p.y)))
        .collect()
}

fn err(src: &str, inp: &DraftInputs) -> DraftError {
    match parse(src) {
        Err(e) => e,
        Ok(d) => match evaluate(&d, inp, &pattern_domain::ToleranceProfile::synthetic_dev()) {
            Err(e) => e,
            Ok(ev) => pattern_draft::build(
                &d,
                &ev,
                &Identity::default(),
                &pattern_domain::ToleranceProfile::synthetic_dev(),
            )
            .expect_err("expected an error"),
        },
    }
}

fn close(a: (f64, f64), b: (f64, f64)) {
    assert!(
        (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9,
        "{a:?} != {b:?}"
    );
}

#[test]
fn constructions_compute_expected_points() {
    let src = square(
        "let half = w / 2\n\
         point m = midpoint a c\n\
         point e = along a c 10mm\n\
         point f = extend a b 2cm\n\
         point g = bisector b a d 10mm\n\
         point h = intersect a c b d\n\
         point i = xy b d\n\
         point k = normal a b m half\n\
         point l = a left min(w, 30mm) + max(1cm, 5mm) - -2mm * 1\n",
    );
    let p = points(&src, &inputs(&[("w", 100.0)], &[]));
    let r = 0.5_f64.sqrt();
    close(p["m"], (50.0, 50.0));
    close(p["e"], (10.0 * r, 10.0 * r));
    close(p["f"], (120.0, 0.0));
    close(p["g"], (10.0 * r, 10.0 * r));
    close(p["h"], (50.0, 50.0));
    close(p["i"], (100.0, 100.0));
    close(p["k"], (50.0, 100.0));
    close(p["l"], (-42.0, 0.0));
}

#[test]
fn circle_line_takes_the_far_solution() {
    let src = format!(
        "{HEAD}input w\npoint a = origin\npoint b = a right w\npoint c = b up w\npoint d = a up w\npoint j = circle_line a 130mm d c\n{SQUARE}"
    );
    let p = points(&src, &inputs(&[("w", 100.0)], &[]));
    // On y = 100 at distance 130 from the origin: x = +sqrt(130^2 - 100^2), the
    // solution farthest along d->c (the other is negative x).
    close(p["j"], (6900.0_f64.sqrt(), 100.0));
    let src = src.replace("130mm", "50mm");
    assert!(err(&src, &inputs(&[("w", 100.0)], &[]))
        .to_string()
        .contains("does not reach"));
}

#[test]
fn units_and_dimensions_are_enforced() {
    let i = inputs(&[("w", 100.0)], &[]);
    // Adding a plain number to a length.
    let e = err(&square("point x = a right w + 4\n"), &i);
    assert!(
        e.to_string().contains("cannot add a length and a number"),
        "{e}"
    );
    // A plain number where a length is required.
    let e = err(&square("point x = a right 4\n"), &i);
    assert!(e.to_string().contains("expected a length"), "{e}");
    // Area is not a length.
    let e = err(&square("point x = a right w * w\n"), &i);
    assert!(e.to_string().contains("area"), "{e}");
    // cm literals are converted to mm.
    let p = points(&square("point x = a right 2.5cm\n"), &i);
    close(p["x"], (25.0, 0.0));
    // Division by zero.
    let e = err(&square("point x = a right w / (w - w) * 1mm\n"), &i);
    assert!(
        e.to_string().contains("division by zero") || e.to_string().contains("expected a length"),
        "{e}"
    );
    let e = err(
        &square("let z = w - w\npoint x = a right w / (z / 1mm)\n"),
        &i,
    );
    assert!(e.to_string().contains("division by zero"), "{e}");
}

#[test]
fn references_must_be_defined_earlier_and_once() {
    let i = inputs(&[("w", 100.0)], &[]);
    let e = err(
        &square("point x = midpoint a later\npoint later = origin\n"),
        &i,
    );
    assert!(e.to_string().contains("not defined above"), "{e}");
    let e = err(&square("point a = origin\n"), &i);
    assert!(e.to_string().contains("already defined"), "{e}");
    let e = err(&square("let w = 3mm\n"), &i);
    assert!(e.to_string().contains("already defined"), "{e}");
    let e = err(&square("point up = origin\n"), &i);
    assert!(e.to_string().contains("reserved"), "{e}");
    let e = err(&square("point Bad = origin\n"), &i);
    assert!(e.to_string().contains("lower-case"), "{e}");
}

#[test]
fn degenerate_constructions_are_refused() {
    let i = inputs(&[("w", 100.0)], &[]);
    let e = err(&square("point x = along a a 1mm\n"), &i);
    assert!(e.to_string().contains("coincide"), "{e}");
    let e = err(&square("point x = intersect a b d c\n"), &i);
    assert!(e.to_string().contains("parallel"), "{e}");
    let e = err(
        &square("point o = a left w\npoint x = bisector b a o 1mm\n"),
        &i,
    );
    assert!(e.to_string().contains("bisector"), "{e}");
    let e = err(&square("point x = a right 200000mm\n"), &i);
    assert!(e.to_string().contains("coordinate budget"), "{e}");
}

#[test]
fn inputs_are_strict_and_values_never_echoed() {
    let src = format!("{HEAD}input w range 10cm..20cm\nparam k range 1cm..2cm\npoint a = origin\npoint b = a right w + k\npoint c = b up w\npoint d = a up w\n{SQUARE}");
    // Missing measurement.
    let e = err(&src, &inputs(&[], &[("k", 15.0)]));
    assert!(e.to_string().contains("'w' is required"), "{e}");
    // Parameters have no default.
    let e = err(&src, &inputs(&[("w", 150.0)], &[]));
    assert!(e.to_string().contains("chosen explicitly"), "{e}");
    // Out of the declared range — and the value itself is not in the message.
    let e = err(&src, &inputs(&[("w", 987.25)], &[("k", 15.0)]));
    assert!(
        e.to_string().contains("outside the range") && !e.to_string().contains("987"),
        "{e}"
    );
    let e = err(&src, &inputs(&[("w", 150.0)], &[("k", 25.0)]));
    assert!(e.to_string().contains("parameter 'k'"), "{e}");
    // Unknown extras are refused.
    let e = err(
        &src,
        &inputs(&[("w", 150.0), ("extra", 1.0)], &[("k", 15.0)]),
    );
    assert!(e.to_string().contains("not used"), "{e}");
    let e = err(&src, &inputs(&[("w", 150.0)], &[("k", 15.0), ("q", 1.0)]));
    assert!(e.to_string().contains("not declared"), "{e}");
    // Non-positive measurements.
    let e = err(&src, &inputs(&[("w", -1.0)], &[("k", 15.0)]));
    assert!(e.to_string().contains("positive"), "{e}");
    // Wrong schema and malformed JSON (no values echoed).
    let mut bad = inputs(&[("w", 150.0)], &[("k", 15.0)]);
    bad.schema_version = "other".into();
    assert!(err(&src, &bad).to_string().contains("schema_version"));
    let e = pattern_draft::parse_inputs(
        br#"{"schema_version":"pattern-draft-inputs/0.1","measurements_mm":{"w":"123456"}}"#,
    )
    .unwrap_err();
    assert!(!e.to_string().contains("123456"), "{e}");
    // Valid case passes.
    run(
        &src,
        &inputs(&[("w", 150.0)], &[("k", 15.0)]),
        &Identity::default(),
    )
    .unwrap();
}

#[test]
fn only_internal_prototypes_are_accepted() {
    let i = inputs(&[("w", 100.0)], &[]);
    let src = square("").replace("status internal_prototype", "status production");
    assert!(matches!(err(&src, &i), DraftError::Status(_)));
    let src = square("").replace("status internal_prototype\n", "");
    assert!(err(&src, &i).to_string().contains("missing 'status'"));
    // Output is production-blocked.
    let (project, report) = run(&square(""), &i, &Identity::default()).unwrap();
    assert!(project.is_synthetic());
    assert_eq!(report.validation_findings, vec!["M1.RESTRICTION.SYNTHETIC"]);
}

#[test]
fn outlines_must_be_continuous_and_pieces_complete() {
    let i = inputs(&[("w", 100.0)], &[]);
    let src = square("").replace("  line c d\n", "  line c a\n");
    assert!(err(&src, &i).to_string().contains("not continuous"));
    let src = square("").replace("  grain a d fixed\n", "");
    assert!(err(&src, &i).to_string().contains("grain"));
    let src = square("").replace("grain a d fixed", "grain a d");
    assert!(err(&src, &i).to_string().contains("explicit policy"));
    let src = square("").replace("end\n", "");
    assert!(err(&src, &i).to_string().contains("missing its 'end'"));
    let src = square("").replace("  line d a\n", "  line d a\n  notch n x\n");
    assert!(
        err(&src, &i).to_string().contains("not defined")
            || err(&src, &i).to_string().contains("outline")
    );
    let src = square("point x = origin\n").replace("  line d a\n", "  line d a\n  notch n x\n");
    assert!(err(&src, &i).to_string().contains("outline point"));
    let src = format!("{HEAD}input w\n");
    assert!(err(&src, &i).to_string().contains("at least one piece"));
}

#[test]
fn curves_produce_smooth_beziers_and_report_lengths() {
    let src = format!(
        "{HEAD}input w\npoint a = origin\npoint b = a right w\npoint c = b up w\npoint d = a up w\npoint m = midpoint a b\npoint n = m down 1cm\n\
piece panel \"Panel\" quantity 1 mirror none\n  curve a n b start down end up\n  line b c\n  line c d\n  line d a\n  grain a d fixed\nend\n\
measure bottom panel a b\nmeasure all panel a a\n"
    );
    let (project, report) = run(&src, &inputs(&[("w", 100.0)], &[]), &Identity::default()).unwrap();
    let piece = &project.pieces[0];
    let curves = piece
        .segments
        .iter()
        .filter(|s| {
            matches!(
                s.geometry,
                pattern_domain::SegmentGeometry::CubicBezier { .. }
            )
        })
        .count();
    assert_eq!(curves, 2);
    let bottom = report
        .measures
        .iter()
        .find(|m| m.code == "bottom")
        .unwrap()
        .length_mm;
    assert!(bottom > 100.0 && bottom < 130.0, "{bottom}");
    let all = report
        .measures
        .iter()
        .find(|m| m.code == "all")
        .unwrap()
        .length_mm;
    assert!((all - report.pieces[0].perimeter_mm).abs() < 1e-9);
    // Outline orientation is detected (this loop runs counter-clockwise).
    assert_eq!(
        piece.sew_perimeter.orientation,
        pattern_domain::Orientation::CounterClockwise
    );
}

#[test]
fn clockwise_outline_is_recorded_as_clockwise() {
    let src = square("").replace(
        "  line a b\n  line b c\n  line c d\n  line d a\n",
        "  line a d\n  line d c\n  line c b\n  line b a\n",
    );
    let (project, _) = run(&src, &inputs(&[("w", 100.0)], &[]), &Identity::default()).unwrap();
    assert_eq!(
        project.pieces[0].sew_perimeter.orientation,
        pattern_domain::Orientation::Clockwise
    );
}

#[test]
fn syntax_errors_carry_line_numbers_and_budgets_hold() {
    let i = inputs(&[("w", 100.0)], &[]);
    let src = square("point x = a right (w\n");
    match err(&src, &i) {
        DraftError::Syntax { line, .. } => assert_eq!(line, 9),
        other => panic!("{other}"),
    }
    assert!(err("garment x\n", &i)
        .to_string()
        .contains("first statement"));
    assert!(err(&square("frobnicate\n"), &i)
        .to_string()
        .contains("unknown statement"));
    let deep = format!("let z = {}w{}\n", "(".repeat(40), ")".repeat(40));
    assert!(err(&square(&deep), &i).to_string().contains("too deep"));
    let long = format!("let z = w{}\n", " + w".repeat(200));
    assert!(matches!(err(&square(&long), &i), DraftError::Budget(_)));
    let many = "let z = w\n".repeat(5000);
    assert!(matches!(parse(&many), Err(DraftError::Budget(_))));
    assert!(err(&square("source \"\x07\"\n"), &i)
        .to_string()
        .contains("control"));
}

#[test]
fn evaluation_is_deterministic() {
    let i = inputs(&[("w", 123.456)], &[]);
    let a = run(
        &square("point m = bisector b a d w / 3\n"),
        &i,
        &Identity::default(),
    )
    .unwrap();
    let b = run(
        &square("point m = bisector b a d w / 3\n"),
        &i,
        &Identity::default(),
    )
    .unwrap();
    assert_eq!(
        serde_json::to_vec(&a.0).unwrap(),
        serde_json::to_vec(&b.0).unwrap()
    );
    assert_eq!(a.1, b.1);
}
