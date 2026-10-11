//! Desktop kernel state behind the native bridge (P1-041..P1-043). Pure Rust,
//! testable without a window. The UI sends intents (command IDs, pointer
//! positions in model mm, typed deltas); it never sends geometry as truth.

use crate::bridge::BridgeError;
use pattern_domain::units::boundary::LengthUnit;
use pattern_domain::{ActorId, DeterministicIdSource, RandomIdSource, ToleranceProfile};
use pattern_editor::{EditorError, EditorSession, EditorState, PointerInput};
use pattern_geometry::V2;
use pattern_interchange::{
    inspect, parse, pcad_neutral, round_trip, DxfLimits, Grouping, ImportPolicy, InspectionReport,
    RoundTripReport,
};
use pattern_view::{DisplayList, Inspector, SelectionMode, MAX_ZOOM, MIN_ZOOM};
use serde::Deserialize;

pub struct KernelState {
    pub editor: EditorSession,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointerPhase {
    /// Click in a selection mode (no tool active).
    Select,
    /// Press while a tool is active.
    Down,
    /// Hover/drag while a tool is active.
    Move,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointerArgs {
    pub phase: PointerPhase,
    pub x_mm: f64,
    pub y_mm: f64,
    pub aperture_mm: f64,
}

fn editor_err(e: EditorError) -> BridgeError {
    match e {
        EditorError::InvalidArgument(a) => BridgeError::InvalidArgument(a.into()),
        other => BridgeError::Refused(other.to_string()),
    }
}

impl KernelState {
    /// Phase 1 start-up document: the synthetic mock trouser base, clearly
    /// labelled `SYNTHETIC_NOT_FOR_PRODUCTION`, until `project.open` is wired.
    pub fn synthetic_demo() -> Self {
        // Local operator identity is a placeholder until desktop sign-in (P1-053).
        let actor = ActorId::generate(&mut DeterministicIdSource::new("desktop-local-operator"));
        Self {
            editor: EditorSession::new(
                pattern_mtm::synthetic::mock_trouser_base(),
                ToleranceProfile::synthetic_dev(),
                actor,
                Box::new(RandomIdSource),
            ),
        }
    }

    pub fn display_list(&mut self, zoom: f64) -> Result<DisplayList, BridgeError> {
        if !zoom.is_finite() || !(MIN_ZOOM..=MAX_ZOOM).contains(&zoom) {
            return Err(BridgeError::InvalidArgument("zoom".into()));
        }
        self.editor.set_preview_zoom(zoom);
        Ok(self.editor.display_list(zoom))
    }

    /// Execute an allowlisted registry command (already validated by the bridge).
    pub fn dispatch(&mut self, id: &str) -> Result<EditorState, BridgeError> {
        match id {
            "history.undo" => self.editor.undo().map_err(editor_err)?,
            "history.redo" => self.editor.redo().map_err(editor_err)?,
            "selection.piece" => self.editor.set_selection_mode(SelectionMode::Piece),
            "selection.segment" => self.editor.set_selection_mode(SelectionMode::Segment),
            "selection.anchor" => self.editor.set_selection_mode(SelectionMode::Anchor),
            "anchor.move" => self.editor.begin_move_anchor(),
            // Camera-only commands are applied by the canvas; the kernel acknowledges them.
            "view.pan" | "view.zoom" | "view.fit_piece" => {}
            other => return Err(BridgeError::NotYetWired(other.into())),
        }
        Ok(self.editor.state())
    }

    pub fn pointer(&mut self, a: PointerArgs) -> Result<EditorState, BridgeError> {
        let input = PointerInput {
            point: V2::new(a.x_mm, a.y_mm),
            aperture_mm: a.aperture_mm,
        };
        match a.phase {
            PointerPhase::Select => self.editor.select_at(input).map(|_| ()),
            PointerPhase::Down => self.editor.tool_pointer_down(input),
            PointerPhase::Move => self.editor.tool_pointer_move(input),
        }
        .map_err(editor_err)?;
        Ok(self.editor.state())
    }

    pub fn type_delta(&mut self, dx_mm: f64, dy_mm: f64) -> Result<EditorState, BridgeError> {
        self.editor
            .tool_type_delta(dx_mm, dy_mm)
            .map_err(editor_err)?;
        Ok(self.editor.state())
    }

    pub fn accept(&mut self) -> Result<EditorState, BridgeError> {
        self.editor.tool_accept().map_err(editor_err)?;
        Ok(self.editor.state())
    }

    pub fn cancel(&mut self) -> EditorState {
        self.editor.tool_cancel();
        self.editor.state()
    }

    pub fn state(&mut self) -> EditorState {
        self.editor.state()
    }

    pub fn inspector(&self) -> Option<Inspector> {
        self.editor.inspector()
    }

    /// Inspect untrusted DXF text under an explicit units policy (P1-049).
    pub fn inspect_dxf(
        &self,
        text: &str,
        units: Option<&str>,
    ) -> Result<InspectionReport, BridgeError> {
        if text.len() > MAX_DXF_BYTES {
            return Err(BridgeError::PayloadTooLarge);
        }
        let units = match units {
            None => None,
            Some("mm") => Some(LengthUnit::Millimetre),
            Some("cm") => Some(LengthUnit::Centimetre),
            Some("m") => Some(LengthUnit::Metre),
            Some("in") => Some(LengthUnit::Inch),
            Some(_) => return Err(BridgeError::InvalidArgument("units".into())),
        };
        let doc = parse(text.as_bytes(), &DxfLimits::default())
            .map_err(|e| BridgeError::Refused(e.to_string()))?;
        Ok(inspect(
            &doc,
            ImportPolicy {
                units,
                grouping: Grouping::ByBlock,
            },
            &pcad_neutral(),
        ))
    }

    /// Export the open document with PCAD-NEUTRAL and verify by round trip (P1-050).
    pub fn export_dxf(&self) -> Result<DxfExport, BridgeError> {
        let (bytes, report) = round_trip(
            self.editor.project(),
            &ToleranceProfile::synthetic_dev(),
            &pcad_neutral(),
        )
        .map_err(|e| BridgeError::Refused(e.to_string()))?;
        Ok(DxfExport {
            dxf: String::from_utf8_lossy(&bytes).into_owned(),
            report,
        })
    }
}

/// Upper bound for DXF text received over IPC.
pub const MAX_DXF_BYTES: usize = 32 << 20;

#[derive(Debug, Clone, serde::Serialize)]
pub struct DxfExport {
    pub dxf: String,
    pub report: RoundTripReport,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_the_demo_document_and_bounds_zoom() {
        let mut k = KernelState::synthetic_demo();
        let l = k.display_list(4.0).unwrap();
        assert!(l.synthetic && l.pieces.len() == 2);
        for bad in [f64::NAN, 0.0, 1e6, -1.0] {
            assert_eq!(
                k.display_list(bad),
                Err(BridgeError::InvalidArgument("zoom".into()))
            );
        }
    }

    #[test]
    fn move_anchor_through_the_bridge_and_undo() {
        let mut k = KernelState::synthetic_demo();
        let a = k.editor.project().pieces[0].anchors[0].position;
        k.dispatch("anchor.move").unwrap();
        let down = PointerArgs {
            phase: PointerPhase::Down,
            x_mm: a.x(),
            y_mm: a.y(),
            aperture_mm: 2.0,
        };
        assert!(k.pointer(down).unwrap().tool.anchor_id.is_some());
        k.type_delta(3.0, 4.0).unwrap();
        let s = k.accept().unwrap();
        assert!(s.can_undo);
        let moved = k.editor.project().pieces[0].anchors[0].position;
        assert!((moved.x() - a.x() - 3.0).abs() < 1e-12 && (moved.y() - a.y() - 4.0).abs() < 1e-12);
        let s = k.dispatch("history.undo").unwrap();
        assert!(!s.can_undo && s.can_redo);
        assert_eq!(k.editor.project().pieces[0].anchors[0].position, a);
        assert!(matches!(
            k.dispatch("project.save"),
            Err(BridgeError::NotYetWired(_))
        ));
        assert!(matches!(k.accept(), Err(BridgeError::Refused(_))));
    }

    #[test]
    fn dxf_export_then_inspect() {
        let k = KernelState::synthetic_demo();
        let out = k.export_dxf().unwrap();
        assert!(out.report.passed);
        let r = k.inspect_dxf(&out.dxf, None).unwrap();
        assert!(r.importable);
        assert!(matches!(
            k.inspect_dxf(&out.dxf, Some("furlong")),
            Err(BridgeError::InvalidArgument(_))
        ));
        assert!(matches!(
            k.inspect_dxf("nonsense", None),
            Err(BridgeError::Refused(_))
        ));
    }

    #[test]
    fn selection_and_inspector() {
        let mut k = KernelState::synthetic_demo();
        k.dispatch("selection.segment").unwrap();
        let a = k.editor.project().pieces[0].anchors[0].position;
        let s = k
            .pointer(PointerArgs {
                phase: PointerPhase::Select,
                x_mm: a.x(),
                y_mm: a.y(),
                aperture_mm: 1.0,
            })
            .unwrap();
        assert!(s.selection.is_some());
        assert!(matches!(k.inspector(), Some(Inspector::Segment { .. })));
        assert!(k
            .pointer(PointerArgs {
                phase: PointerPhase::Select,
                x_mm: f64::NAN,
                y_mm: 0.0,
                aperture_mm: 1.0
            })
            .is_err());
    }
}
