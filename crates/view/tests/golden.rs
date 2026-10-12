//! Golden projections shared with the TypeScript canvas (D-0014).

use pattern_domain::ToleranceProfile;
use pattern_geometry::{BoundingBox, V2};
use pattern_view::{display_list, piece_bounds, Viewport};
use serde_json::{json, Value};

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn check_golden(rel: &str, value: &Value) {
    let path = root().join(rel);
    let text = serde_json::to_string_pretty(value).unwrap() + "\n";
    if std::env::var("UPDATE_GOLDEN").as_deref() == Ok("1") {
        std::fs::write(&path, &text).unwrap();
    }
    let have = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert_eq!(
        have, text,
        "{rel} is stale; regenerate with UPDATE_GOLDEN=1"
    );
}

fn v(vp: &Viewport) -> Value {
    json!({"centre_x_mm": vp.centre_x_mm, "centre_y_mm": vp.centre_y_mm, "zoom": vp.zoom,
           "width_px": vp.width_px, "height_px": vp.height_px, "matrix": vp.matrix()})
}

#[test]
fn viewport_golden_cases() {
    let mut cases = vec![];
    let start = Viewport::new(1200.0, 800.0).unwrap();
    let mut vp = start;
    let cursor = V2::new(913.0, 251.0);
    let mut steps = vec![];
    for (op, args) in [
        (
            "zoom_at",
            json!({"factor": 4.0, "at": [cursor.x, cursor.y]}),
        ),
        (
            "zoom_at",
            json!({"factor": 4.0, "at": [cursor.x, cursor.y]}),
        ),
        ("pan_px", json!({"dx": -37.5, "dy": 12.25})),
        ("zoom_at", json!({"factor": 0.0625, "at": [17.0, 790.0]})),
        ("with_zoom", json!({"zoom": 16.0})),
        (
            "fit",
            json!({"bounds": [-120.0, 15.5, 610.0, 1104.0], "margin_px": 24.0}),
        ),
        ("resized", json!({"width": 640.0, "height": 480.0})),
        ("zoom_at", json!({"factor": 1e9, "at": [0.0, 0.0]})),
    ] {
        vp = match op {
            "zoom_at" => vp
                .zoom_at(
                    args["factor"].as_f64().unwrap(),
                    V2::new(
                        args["at"][0].as_f64().unwrap(),
                        args["at"][1].as_f64().unwrap(),
                    ),
                )
                .unwrap(),
            "pan_px" => vp
                .pan_px(args["dx"].as_f64().unwrap(), args["dy"].as_f64().unwrap())
                .unwrap(),
            "with_zoom" => vp.with_zoom(args["zoom"].as_f64().unwrap()).unwrap(),
            "fit" => {
                let b = &args["bounds"];
                let f = |i| b[i].as_f64().unwrap();
                vp.fit(
                    &BoundingBox {
                        min: V2::new(f(0), f(1)),
                        max: V2::new(f(2), f(3)),
                    },
                    args["margin_px"].as_f64().unwrap(),
                )
                .unwrap()
            }
            "resized" => vp
                .resized(
                    args["width"].as_f64().unwrap(),
                    args["height"].as_f64().unwrap(),
                )
                .unwrap(),
            _ => unreachable!(),
        };
        let probe = V2::new(321.0, -45.5);
        let s = vp.to_screen(probe);
        let back = vp.to_model(V2::new(100.0, 50.0));
        steps.push(json!({"op": op, "args": args, "result": v(&vp),
            "to_screen": {"model": [probe.x, probe.y], "screen": [s.x, s.y]},
            "to_model": {"screen": [100.0, 50.0], "model": [back.x, back.y]}}));
    }
    cases.push(json!({"start": v(&start), "steps": steps}));
    check_golden(
        "fixtures/view/viewport_golden.json",
        &json!({"schema_version": "viewport-golden/0.1", "px_per_mm_at_100": pattern_view::PX_PER_MM_AT_100,
                "min_zoom": pattern_view::MIN_ZOOM, "max_zoom": pattern_view::MAX_ZOOM, "cases": cases}),
    );
}

#[test]
fn mock_trouser_display_list_golden_and_fit() {
    let project = pattern_mtm::synthetic::mock_trouser_base();
    let tol = ToleranceProfile::synthetic_dev();
    let list = display_list(&project, &tol, 1.0);
    assert!(list.synthetic && list.pieces.len() == 2);
    for p in &list.pieces {
        assert!(p.unresolved.is_empty());
        assert!(p.segments.iter().any(|s| s.on_perimeter));
    }
    // Finer zoom → finer (or equal) flattening, never coarser than the profile.
    assert!(display_list(&project, &tol, 16.0).flatten_deviation_mm <= list.flatten_deviation_mm);
    assert!(display_list(&project, &tol, 64.0).flatten_deviation_mm >= tol.flattening_deviation_mm);
    let bb = piece_bounds(&list, &list.pieces[1].piece_id).unwrap();
    let vp = Viewport::new(1000.0, 700.0)
        .unwrap()
        .fit(&bb, 20.0)
        .unwrap();
    let vis = vp.visible_bounds();
    assert!(
        vis.min.x <= bb.min.x
            && vis.max.x >= bb.max.x
            && vis.min.y <= bb.min.y
            && vis.max.y >= bb.max.y
    );
    check_golden(
        "fixtures/view/mock_trouser_display_list.json",
        &serde_json::to_value(&list).unwrap(),
    );
}

/// SPIKE-001: projection of the internal-prototype draft for the web demo.
#[test]
fn prototype_draft_display_list_golden() {
    let dir = root().join("fixtures/drafts/zarapkar_pleated_pants");
    let src = std::fs::read_to_string(dir.join("pleated_pants.draft")).unwrap();
    let inputs =
        pattern_draft::parse_inputs(&std::fs::read(dir.join("inputs_book_example.json")).unwrap())
            .unwrap();
    let (mut project, _) =
        pattern_draft::run(&src, &inputs, &pattern_draft::Identity::default()).unwrap();
    // Place the back beside the front for viewing (the draft overlays them, as on paper).
    // Display-only: the canonical package keeps draft coordinates.
    let tol = ToleranceProfile::synthetic_dev();
    let shift = 120.0 + {
        let list = display_list(&project, &tol, 1.0);
        let front = list
            .pieces
            .iter()
            .find(|p| p.piece_code == "front")
            .unwrap();
        let back = list.pieces.iter().find(|p| p.piece_code == "back").unwrap();
        let f = piece_bounds(&list, &front.piece_id).unwrap();
        let b = piece_bounds(&list, &back.piece_id).unwrap();
        f.max.x - b.min.x
    };
    for piece in project.pieces.iter_mut().filter(|p| p.piece_code == "back") {
        let mv = |p: &mut pattern_domain::Point2| {
            *p = pattern_domain::Point2::new(p.x() + shift, p.y()).unwrap();
        };
        for a in &mut piece.anchors {
            mv(&mut a.position);
        }
        for s in &mut piece.segments {
            if let pattern_domain::SegmentGeometry::CubicBezier {
                control_1,
                control_2,
            } = &mut s.geometry
            {
                mv(control_1);
                mv(control_2);
            }
        }
        mv(&mut piece.grain.start);
        mv(&mut piece.grain.end);
    }
    let list = display_list(&project, &tol, 1.0);
    assert!(list.synthetic && list.pieces.len() == 2);
    assert!(list.pieces.iter().all(|p| p.unresolved.is_empty()));
    check_golden(
        "fixtures/view/zarapkar_prototype_display_list.json",
        &serde_json::to_value(&list).unwrap(),
    );
}

#[test]
fn projection_never_changes_the_project() {
    let project = pattern_mtm::synthetic::mock_trouser_base();
    let before = serde_json::to_string(&project).unwrap();
    let _ = display_list(&project, &ToleranceProfile::synthetic_dev(), 4.0);
    assert_eq!(serde_json::to_string(&project).unwrap(), before);
}
