//! Tool state (serialisable for the UI prompt rail).

use pattern_view::{DisplayPiece, Snap};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    None,
    MoveAnchor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolPhase {
    Idle,
    Picked,
    Previewing,
}

/// Disposable preview of the edited piece. Never persisted.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Preview {
    pub target: [f64; 2],
    pub delta: [f64; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snap: Option<Snap>,
    pub piece: DisplayPiece,
    /// Non-blocking findings the edit would introduce (editing level).
    pub warnings: Vec<String>,
    /// Why accepting would be refused (state would not be saveable), if so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ToolState {
    pub tool: ToolKind,
    pub phase: ToolPhase,
    /// Prompt rail text: current phase and acceptable next input.
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<Preview>,
}

pub const PROMPT_NONE: &str = "Choose a tool.";
pub const PROMPT_IDLE: &str = "Move anchor: click an anchor to move. Esc to leave the tool.";
pub const PROMPT_PICKED: &str =
    "Move the pointer to the new position or type a delta (dx, dy in mm). Enter or click accepts; Esc cancels.";
