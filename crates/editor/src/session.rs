//! Editor session: command session + selection + tool.

use crate::tool::*;
use pattern_commands::{
    CommandError, CommandKind, ControlPointPolicy, DomainCommand, MoveTarget, Session, SessionError,
};
use pattern_domain::{
    ActorId, AnchorId, CommandId, IdSource, PatternProject, PieceId, Point2, ToleranceProfile,
};
use pattern_geometry::V2;
use pattern_view::{
    display_list, display_piece, inspect, pick, snap, DisplayList, Inspector, SelectionMode,
    SnapKind, SnapRequest, Target,
};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum EditorError {
    #[error("invalid argument: {0}")]
    InvalidArgument(&'static str),
    #[error("no tool step is in progress")]
    NoToolStep,
    #[error("edit refused: {0}")]
    Refused(String),
    #[error(transparent)]
    Session(#[from] SessionError),
}

/// Pointer input in model space with the aperture already converted to mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerInput {
    pub point: V2,
    pub aperture_mm: f64,
}

/// Global editor state for the UI (undo/redo availability, selection, tool).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EditorState {
    pub revision_id: String,
    /// Increments on every document change (accept, undo, redo); projections refresh on change.
    pub document_version: u64,
    pub synthetic: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub dirty: bool,
    pub selection_mode: SelectionMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<Target>,
    pub tool: ToolState,
}

struct MoveStep {
    piece_id: PieceId,
    anchor_id: AnchorId,
    origin: V2,
    target: Option<(V2, Option<pattern_view::Snap>)>,
}

/// Snap kinds used by the move-anchor tool (grid excluded: no grid policy yet).
pub const MOVE_SNAPS: [SnapKind; 4] = [
    SnapKind::Endpoint,
    SnapKind::SemanticAnchor,
    SnapKind::Midpoint,
    SnapKind::Nearest,
];

pub struct EditorSession {
    session: Session<Vec<u8>>,
    tol: ToleranceProfile,
    actor: ActorId,
    ids: Box<dyn IdSource + Send>,
    mode: SelectionMode,
    selection: Option<Target>,
    tool: ToolKind,
    step: Option<MoveStep>,
    committed: u64,
    /// Zoom used for preview projections.
    preview_zoom: f64,
    pub control_policy: ControlPointPolicy,
}

impl EditorSession {
    pub fn new(
        project: PatternProject,
        tol: ToleranceProfile,
        actor: ActorId,
        ids: Box<dyn IdSource + Send>,
    ) -> Self {
        Self {
            session: Session::in_memory(project, tol.clone()),
            tol,
            actor,
            ids,
            mode: SelectionMode::Piece,
            selection: None,
            tool: ToolKind::None,
            step: None,
            committed: 0,
            preview_zoom: 1.0,
            control_policy: ControlPointPolicy::TranslateAdjacent,
        }
    }

    pub fn project(&self) -> &PatternProject {
        self.session.project()
    }

    pub fn display_list(&self, zoom: f64) -> DisplayList {
        display_list(self.project(), &self.tol, zoom)
    }

    // ------------------------------------------------------------ selection (P1-042)

    pub fn set_selection_mode(&mut self, mode: SelectionMode) {
        self.mode = mode;
        self.selection = None;
    }

    /// Select under the pointer in the current mode; empty space clears.
    pub fn select_at(&mut self, input: PointerInput) -> Result<Option<Target>, EditorError> {
        check(input)?;
        self.selection = pick(
            self.project(),
            &self.tol,
            input.point,
            input.aperture_mm,
            self.mode,
        )
        .map(|h| h.target);
        Ok(self.selection.clone())
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    pub fn inspector(&self) -> Option<Inspector> {
        self.selection
            .as_ref()
            .and_then(|t| inspect(self.project(), &self.tol, t))
    }

    // ------------------------------------------------------------ move-anchor tool (P1-043)

    pub fn begin_move_anchor(&mut self) {
        self.tool = ToolKind::MoveAnchor;
        self.step = None;
        // A selected anchor becomes the picked anchor immediately.
        if let Some(Target::Anchor {
            piece_id,
            anchor_id,
        }) = self.selection.clone()
        {
            self.pick_anchor(&piece_id, &anchor_id);
        }
    }

    fn pick_anchor(&mut self, piece_id: &str, anchor_id: &str) -> bool {
        let found = self
            .project()
            .pieces
            .iter()
            .find(|p| p.piece_id.to_string() == piece_id)
            .and_then(|p| {
                p.anchors
                    .iter()
                    .find(|a| a.anchor_id.to_string() == anchor_id)
                    .map(|a| (p.piece_id, a.anchor_id, V2::from(a.position)))
            });
        match found {
            Some((piece_id, anchor_id, origin)) => {
                self.step = Some(MoveStep {
                    piece_id,
                    anchor_id,
                    origin,
                    target: None,
                });
                self.selection = Some(Target::Anchor {
                    piece_id: piece_id.to_string(),
                    anchor_id: anchor_id.to_string(),
                });
                true
            }
            None => false,
        }
    }

    /// Pointer press: in `idle` picks an anchor; while previewing, accepts.
    pub fn tool_pointer_down(&mut self, input: PointerInput) -> Result<(), EditorError> {
        check(input)?;
        if self.tool != ToolKind::MoveAnchor {
            return Ok(());
        }
        match &self.step {
            None => {
                if let Some(h) = pick(
                    self.project(),
                    &self.tol,
                    input.point,
                    input.aperture_mm,
                    SelectionMode::Anchor,
                ) {
                    if let Target::Anchor {
                        piece_id,
                        anchor_id,
                    } = h.target
                    {
                        self.pick_anchor(&piece_id, &anchor_id);
                    }
                }
                Ok(())
            }
            Some(s) if s.target.is_some() => self.tool_accept().map(|_| ()),
            Some(_) => Ok(()),
        }
    }

    /// Pointer move: updates the snapped preview target.
    pub fn tool_pointer_move(&mut self, input: PointerInput) -> Result<(), EditorError> {
        check(input)?;
        let Some(step) = &self.step else {
            return Ok(());
        };
        let req = SnapRequest {
            point: [input.point.x, input.point.y],
            aperture_mm: input.aperture_mm,
            kinds: MOVE_SNAPS.to_vec(),
            grid_mm: None,
            exclude_anchor_id: Some(step.anchor_id.to_string()),
        };
        let s = snap(self.project(), &self.tol, &req);
        let target = s
            .as_ref()
            .map_or(input.point, |s| V2::new(s.point[0], s.point[1]));
        if let Some(step) = &mut self.step {
            step.target = Some((target, s));
        }
        Ok(())
    }

    /// Exact typed offset from the picked anchor's original position (no snapping).
    pub fn tool_type_delta(&mut self, dx_mm: f64, dy_mm: f64) -> Result<(), EditorError> {
        if !(dx_mm.is_finite() && dy_mm.is_finite()) {
            return Err(EditorError::InvalidArgument("delta"));
        }
        let step = self.step.as_mut().ok_or(EditorError::NoToolStep)?;
        step.target = Some((step.origin + V2::new(dx_mm, dy_mm), None));
        Ok(())
    }

    fn command_for(&mut self) -> Result<DomainCommand, EditorError> {
        let step = self.step.as_ref().ok_or(EditorError::NoToolStep)?;
        let (t, _) = step.target.as_ref().ok_or(EditorError::NoToolStep)?;
        let position = Point2::new(t.x, t.y).map_err(|_| EditorError::InvalidArgument("target"))?;
        let kind = CommandKind::MoveAnchor {
            piece_id: step.piece_id,
            anchor_id: step.anchor_id,
            target: MoveTarget::Absolute { position },
            control_policy: self.control_policy,
        };
        Ok(DomainCommand::new(
            CommandId::generate(self.ids.as_mut()),
            self.actor,
            kind,
        ))
    }

    /// Disposable preview of the current step (never persisted).
    pub fn preview(&mut self) -> Option<Preview> {
        let step = self.step.as_ref()?;
        let (target, snap) = step.target.clone()?;
        let (piece_id, origin) = (step.piece_id, step.origin);
        let cmd = self.command_for().ok()?;
        let delta = [target.x - origin.x, target.y - origin.y];
        match self.session.engine().preview(self.project(), &cmd) {
            Ok((next, _applied)) => {
                let piece = next.pieces.iter().find(|p| p.piece_id == piece_id)?;
                // Everything the result would still need fixing before review.
                let pid = piece_id.to_string();
                let report = pattern_validation::validate_project(&next, &self.tol);
                let warnings = report
                    .findings
                    .iter()
                    .filter(|f| {
                        f.piece_id.as_deref() == Some(pid.as_str())
                            && f.severity != pattern_validation::Severity::Info
                    })
                    .map(|f| format!("{}: {}", f.rule_id, f.message))
                    .collect();
                Some(Preview {
                    target: [target.x, target.y],
                    delta,
                    snap,
                    piece: display_piece(piece, &self.tol, self.preview_zoom),
                    warnings,
                    blocked: None,
                })
            }
            Err(e) => {
                let piece = self
                    .project()
                    .pieces
                    .iter()
                    .find(|p| p.piece_id == piece_id)?;
                Some(Preview {
                    target: [target.x, target.y],
                    delta,
                    snap,
                    piece: display_piece(piece, &self.tol, self.preview_zoom),
                    warnings: vec![],
                    blocked: Some(refusal(&e)),
                })
            }
        }
    }

    /// Accept: execute the move as one domain command (undoable, journaled).
    pub fn tool_accept(&mut self) -> Result<String, EditorError> {
        let cmd = self.command_for()?;
        let id = cmd.command_id.to_string();
        match self.session.execute(cmd) {
            Ok(_) => {
                self.committed += 1;
                self.step = None; // stay in the tool, ready for the next anchor
                Ok(id)
            }
            Err(SessionError::Command(e)) => Err(EditorError::Refused(refusal(&e))),
            Err(e) => Err(e.into()),
        }
    }

    /// Cancel the current step (or leave the tool when idle). Nothing changes.
    pub fn tool_cancel(&mut self) {
        if self.step.take().is_none() {
            self.tool = ToolKind::None;
        }
    }

    pub fn set_preview_zoom(&mut self, zoom: f64) {
        if zoom.is_finite() && zoom > 0.0 {
            self.preview_zoom = zoom;
        }
    }

    // ------------------------------------------------------------ history

    pub fn undo(&mut self) -> Result<(), EditorError> {
        self.step = None;
        self.session.undo()?;
        self.committed += 1;
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), EditorError> {
        self.step = None;
        self.session.redo()?;
        self.committed += 1;
        Ok(())
    }

    pub fn state(&mut self) -> EditorState {
        let preview = self.preview();
        let (phase, prompt) = match (&self.tool, &self.step) {
            (ToolKind::None, _) => (ToolPhase::Idle, PROMPT_NONE),
            (ToolKind::MoveAnchor, None) => (ToolPhase::Idle, PROMPT_IDLE),
            (ToolKind::MoveAnchor, Some(s)) if s.target.is_none() => {
                (ToolPhase::Picked, PROMPT_PICKED)
            }
            (ToolKind::MoveAnchor, Some(_)) => (ToolPhase::Previewing, PROMPT_PICKED),
        };
        let h = self.session.history();
        EditorState {
            revision_id: self.project().revision_id.to_string(),
            document_version: self.committed,
            synthetic: self.project().is_synthetic(),
            can_undo: h.can_undo(),
            can_redo: h.can_redo(),
            dirty: h.can_undo(),
            selection_mode: self.mode,
            selection: self.selection.clone(),
            tool: ToolState {
                tool: self.tool,
                phase,
                prompt: prompt.into(),
                anchor_id: self.step.as_ref().map(|s| s.anchor_id.to_string()),
                origin: self.step.as_ref().map(|s| [s.origin.x, s.origin.y]),
                preview,
            },
        }
    }
}

fn check(input: PointerInput) -> Result<(), EditorError> {
    if !input.point.is_finite() {
        return Err(EditorError::InvalidArgument("point"));
    }
    if !(input.aperture_mm.is_finite()
        && (0.0..=pattern_view::MAX_APERTURE_MM).contains(&input.aperture_mm))
    {
        return Err(EditorError::InvalidArgument("aperture_mm"));
    }
    Ok(())
}

fn refusal(e: &CommandError) -> String {
    match e {
        CommandError::Rejected(f) => f.first().map_or_else(
            || "the result would not be saveable".into(),
            |f| format!("{}: {}", f.rule_id, f.message),
        ),
        other => other.to_string(),
    }
}
