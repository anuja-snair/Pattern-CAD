#![allow(clippy::float_cmp)] // exact typed deltas and restored coordinates are compared exactly
use pattern_domain::{ActorId, DeterministicIdSource, PatternProject, ToleranceProfile};
use pattern_editor::{EditorError, EditorSession, PointerInput, ToolKind, ToolPhase};
use pattern_geometry::V2;
use pattern_view::{Inspector, SelectionMode, Target, Viewport};

fn session() -> EditorSession {
    let mut ids = DeterministicIdSource::new("editor-test");
    let actor = ActorId::generate(&mut ids);
    EditorSession::new(
        pattern_mtm::synthetic::mock_trouser_base(),
        ToleranceProfile::synthetic_dev(),
        actor,
        Box::new(ids),
    )
}

fn anchor_pos(p: &PatternProject, piece: usize, anchor: usize) -> V2 {
    V2::from(p.pieces[piece].anchors[anchor].position)
}

fn at(p: V2) -> PointerInput {
    PointerInput {
        point: p,
        aperture_mm: 2.0,
    }
}

#[test]
fn selection_modes_and_inspector() {
    let mut e = session();
    e.set_selection_mode(SelectionMode::Anchor);
    let a = anchor_pos(e.project(), 0, 0);
    let t = e.select_at(at(a + V2::new(0.5, 0.0))).unwrap().unwrap();
    assert!(matches!(t, Target::Anchor { .. }));
    assert!(matches!(e.inspector(), Some(Inspector::Anchor { .. })));
    assert_eq!(e.select_at(at(V2::new(-9.0e4, 9.0e4))).unwrap(), None);
    assert!(e.inspector().is_none());
    assert!(matches!(
        e.select_at(PointerInput {
            point: V2::new(f64::NAN, 0.0),
            aperture_mm: 1.0
        }),
        Err(EditorError::InvalidArgument(_))
    ));
}

#[test]
fn pick_preview_accept_undo_redo() {
    let mut e = session();
    let before = e.project().clone();
    let a = anchor_pos(e.project(), 0, 0);
    e.begin_move_anchor();
    assert_eq!(
        (e.state().tool.tool, e.state().tool.phase),
        (ToolKind::MoveAnchor, ToolPhase::Idle)
    );
    e.tool_pointer_down(at(a + V2::new(0.4, 0.4))).unwrap();
    assert_eq!(e.state().tool.phase, ToolPhase::Picked);
    e.tool_type_delta(5.0, -2.5).unwrap();
    let s = e.state();
    assert_eq!(s.tool.phase, ToolPhase::Previewing);
    let pv = s.tool.preview.unwrap();
    assert_eq!(pv.delta, [5.0, -2.5]);
    assert!(pv.blocked.is_none());
    assert_eq!(e.project(), &before, "preview must not change the document");
    e.tool_accept().unwrap();
    assert_eq!(anchor_pos(e.project(), 0, 0), a + V2::new(5.0, -2.5));
    let s = e.state();
    assert!(
        s.can_undo
            && s.dirty
            && s.tool.phase == ToolPhase::Idle
            && s.tool.tool == ToolKind::MoveAnchor
    );
    e.undo().unwrap();
    assert_eq!(e.project(), &before);
    e.redo().unwrap();
    assert_eq!(anchor_pos(e.project(), 0, 0), a + V2::new(5.0, -2.5));
}

#[test]
fn cancel_changes_nothing_and_second_cancel_leaves_tool() {
    let mut e = session();
    let before = e.project().clone();
    e.begin_move_anchor();
    e.tool_pointer_down(at(anchor_pos(e.project(), 1, 2)))
        .unwrap();
    e.tool_pointer_move(at(V2::new(1.0e3, 1.0e3))).unwrap();
    e.tool_cancel();
    assert_eq!(e.project(), &before);
    assert_eq!(e.state().tool.phase, ToolPhase::Idle);
    e.tool_cancel();
    assert_eq!(e.state().tool.tool, ToolKind::None);
    assert!(matches!(e.tool_accept(), Err(EditorError::NoToolStep)));
}

#[test]
fn refused_edit_reports_reason_and_keeps_document() {
    let mut e = session();
    let start = anchor_pos(e.project(), 0, 0);
    let before = e.project().clone();
    e.begin_move_anchor();
    e.tool_pointer_down(at(start)).unwrap();
    // Beyond the tolerance profile coordinate budget: refused by the engine.
    e.tool_type_delta(2.0e5, 0.0).unwrap();
    let blocked = e.state().tool.preview.unwrap().blocked.unwrap();
    assert!(blocked.contains("coordinate budget"), "{blocked}");
    assert!(matches!(e.tool_accept(), Err(EditorError::Refused(_))));
    assert_eq!(e.project(), &before);
    // A degenerate (zero-length) segment is allowed while editing but reported.
    let piece = e.project().pieces[0].clone();
    let seg = &piece.segments[0];
    let s0 = V2::from(piece.anchor(seg.start_anchor).unwrap().position);
    let s1 = V2::from(piece.anchor(seg.end_anchor).unwrap().position);
    e.tool_cancel();
    e.clear_selection(); // otherwise the still-selected anchor is picked again
    e.begin_move_anchor();
    e.tool_pointer_down(at(s0)).unwrap();
    e.tool_type_delta(s1.x - s0.x, s1.y - s0.y).unwrap();
    let pv = e.state().tool.preview.unwrap();
    assert!(pv.blocked.is_none() && !pv.warnings.is_empty(), "{pv:?}");
}

#[test]
fn snapping_during_move_excludes_the_moving_anchor() {
    let mut e = session();
    let a = anchor_pos(e.project(), 0, 0);
    let other = anchor_pos(e.project(), 1, 0);
    e.begin_move_anchor();
    e.tool_pointer_down(at(a)).unwrap();
    e.tool_pointer_move(at(other + V2::new(0.7, -0.6))).unwrap();
    let pv = e.state().tool.preview.unwrap();
    assert_eq!(pv.target, [other.x, other.y]);
    assert!(pv.snap.is_some());
    // Near its own origin, the moving anchor does not snap to itself.
    e.tool_pointer_move(at(a + V2::new(0.3, 0.0))).unwrap();
    let pv = e.state().tool.preview.unwrap();
    assert_ne!(pv.target, [a.x, a.y]);
}

#[test]
fn works_at_100_400_and_1600_percent() {
    for zoom in [1.0, 4.0, 16.0] {
        let mut e = session();
        let a = anchor_pos(e.project(), 0, 0);
        let vp = Viewport::new(1000.0, 700.0)
            .unwrap()
            .with_zoom(zoom)
            .unwrap();
        let vp = Viewport {
            centre_x_mm: a.x,
            centre_y_mm: a.y,
            ..vp
        };
        let aperture = vp.px_to_mm(6.0);
        // Click 3 px away from the anchor on screen.
        let screen = vp.to_screen(a) + V2::new(3.0, 0.0);
        e.begin_move_anchor();
        e.tool_pointer_down(PointerInput {
            point: vp.to_model(screen),
            aperture_mm: aperture,
        })
        .unwrap();
        assert_eq!(e.state().tool.phase, ToolPhase::Picked, "zoom {zoom}");
        // Drag 40 px right in empty space (no snap within 6 px), click to accept.
        let drop = vp.to_model(vp.to_screen(a) + V2::new(40.0, 0.0));
        let input = PointerInput {
            point: drop,
            aperture_mm: 0.0,
        };
        e.tool_pointer_move(input).unwrap();
        e.tool_pointer_down(input).unwrap();
        let moved = anchor_pos(e.project(), 0, 0);
        assert!(
            ((moved.x - a.x) - 40.0 / vp.scale()).abs() < 1e-9,
            "zoom {zoom}"
        );
    }
}
