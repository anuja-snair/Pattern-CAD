#![allow(clippy::float_cmp)] // exact copies of stored coordinates are compared
use pattern_domain::{AnchorKind, PatternProject, ToleranceProfile};
use pattern_geometry::{Curve, V2};
use pattern_view::{inspect, pick, snap, Inspector, SelectionMode, SnapKind, SnapRequest, Target};

fn setup() -> (PatternProject, ToleranceProfile) {
    (
        pattern_mtm::synthetic::mock_trouser_base(),
        ToleranceProfile::synthetic_dev(),
    )
}

fn req(p: V2, kinds: &[SnapKind]) -> SnapRequest {
    SnapRequest {
        point: [p.x, p.y],
        aperture_mm: 5.0,
        kinds: kinds.to_vec(),
        grid_mm: None,
        exclude_anchor_id: None,
    }
}

#[test]
fn picks_anchor_segment_and_piece() {
    let (proj, tol) = setup();
    let piece = &proj.pieces[0];
    let a = &piece.anchors[0];
    let p = V2::from(a.position) + V2::new(0.3, -0.2);
    let hit = pick(&proj, &tol, p, 2.0, SelectionMode::Anchor).unwrap();
    assert_eq!(
        hit.target,
        Target::Anchor {
            piece_id: piece.piece_id.to_string(),
            anchor_id: a.anchor_id.to_string()
        }
    );

    let seg = &piece.segments[0];
    let c = Curve::from_segment(piece, seg).unwrap();
    let mid = c.eval(0.5).unwrap();
    let hit = pick(&proj, &tol, mid, 1.0, SelectionMode::Segment).unwrap();
    assert!(hit.distance_mm < 1e-6);
    assert!(
        matches!(hit.target, Target::Segment { ref piece_id, .. } if *piece_id == piece.piece_id.to_string())
    );

    // A point strictly inside the perimeter selects the piece with distance 0.
    let b = &proj.pieces[1];
    let centroid = b
        .anchors
        .iter()
        .fold(V2::ZERO, |s, a| s + V2::from(a.position))
        * (1.0 / b.anchors.len() as f64);
    let hit = pick(&proj, &tol, centroid, 0.5, SelectionMode::Piece).unwrap();
    assert_eq!(
        hit.target,
        Target::Piece {
            piece_id: b.piece_id.to_string()
        }
    );
    assert!(hit.distance_mm.abs() < f64::EPSILON);
}

#[test]
fn nothing_outside_aperture_and_hostile_input_is_rejected() {
    let (proj, tol) = setup();
    assert!(pick(
        &proj,
        &tol,
        V2::new(-5.0e4, -5.0e4),
        10.0,
        SelectionMode::Segment
    )
    .is_none());
    assert!(pick(
        &proj,
        &tol,
        V2::new(f64::NAN, 0.0),
        10.0,
        SelectionMode::Anchor
    )
    .is_none());
    assert!(pick(&proj, &tol, V2::ZERO, 1.0e9, SelectionMode::Anchor).is_none());
    assert!(pick(&proj, &tol, V2::ZERO, -1.0, SelectionMode::Anchor).is_none());
}

#[test]
fn snap_priority_exclusion_and_grid() {
    let (proj, tol) = setup();
    let piece = &proj.pieces[0];
    let a = piece
        .anchors
        .iter()
        .find(|a| a.kind == AnchorKind::Vertex)
        .unwrap();
    let near = V2::from(a.position) + V2::new(1.0, 0.5);
    let all = [
        SnapKind::Endpoint,
        SnapKind::Midpoint,
        SnapKind::Nearest,
        SnapKind::Grid,
    ];
    // Endpoint outranks a closer "nearest on segment" point.
    let s = snap(&proj, &tol, &req(near, &all)).unwrap();
    assert_eq!(s.kind, SnapKind::Endpoint);
    assert_eq!(s.point, [a.position.x(), a.position.y()]);
    // Excluding the dragged anchor removes it and its own segments.
    let mut r = req(near, &all);
    r.exclude_anchor_id = Some(a.anchor_id.to_string());
    let excluded = Target::Anchor {
        piece_id: piece.piece_id.to_string(),
        anchor_id: a.anchor_id.to_string(),
    };
    if let Some(s2) = snap(&proj, &tol, &r) {
        assert_ne!(s2.target, Some(excluded));
        if let Some(Target::Segment { segment_id, .. }) = &s2.target {
            let seg = piece
                .segments
                .iter()
                .find(|x| x.segment_id.to_string() == *segment_id)
                .unwrap();
            assert!(seg.start_anchor != a.anchor_id && seg.end_anchor != a.anchor_id);
        }
    }
    // Grid only.
    let mut g = req(V2::new(12.4, -7.6), &[SnapKind::Grid]);
    g.grid_mm = Some(5.0);
    let s3 = snap(&proj, &tol, &g).unwrap();
    assert_eq!((s3.kind, s3.point), (SnapKind::Grid, [10.0, -10.0]));
    // Nothing requested → nothing.
    assert!(snap(&proj, &tol, &req(near, &[])).is_none());
}

#[test]
fn midpoint_is_at_half_arc_length() {
    let (proj, tol) = setup();
    let piece = &proj.pieces[0];
    let seg = &piece.segments[1];
    let c = Curve::from_segment(piece, seg).unwrap();
    let t = c
        .param_at_length(c.length(&tol).unwrap() / 2.0, &tol)
        .unwrap();
    let m = c.eval(t).unwrap();
    let s = snap(
        &proj,
        &tol,
        &req(m + V2::new(0.05, 0.05), &[SnapKind::Midpoint]),
    )
    .unwrap();
    assert!((V2::new(s.point[0], s.point[1]) - m).norm() < 1e-9);
}

#[test]
fn inspector_reports_numbers_and_ids() {
    let (proj, tol) = setup();
    let piece = &proj.pieces[0];
    let pid = piece.piece_id.to_string();
    match inspect(
        &proj,
        &tol,
        &Target::Piece {
            piece_id: pid.clone(),
        },
    )
    .unwrap()
    {
        Inspector::Piece {
            perimeter_length_mm,
            area_mm2,
            segment_count,
            name,
            ..
        } => {
            assert!(perimeter_length_mm.unwrap() > 0.0 && area_mm2.unwrap() > 0.0);
            assert_eq!(
                (segment_count, name),
                (piece.segments.len(), piece.name.clone())
            );
        }
        other => panic!("{other:?}"),
    }
    let a = &piece.anchors[0];
    match inspect(
        &proj,
        &tol,
        &Target::Anchor {
            piece_id: pid.clone(),
            anchor_id: a.anchor_id.to_string(),
        },
    )
    .unwrap()
    {
        Inspector::Anchor {
            x_mm,
            y_mm,
            connected_segments,
            ..
        } => {
            assert_eq!((x_mm, y_mm), (a.position.x(), a.position.y()));
            assert!(!connected_segments.is_empty() || a.kind == AnchorKind::NamedPoint);
        }
        other => panic!("{other:?}"),
    }
    assert!(inspect(
        &proj,
        &tol,
        &Target::Piece {
            piece_id: "nope".into()
        }
    )
    .is_none());
}
