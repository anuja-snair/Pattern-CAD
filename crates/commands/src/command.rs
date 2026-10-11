//! Serialisable command envelope.

use pattern_domain::{ActorId, AnchorId, CommandId, PieceId, Point2, Vector2};
use serde::{Deserialize, Serialize};

pub const COMMAND_SCHEMA_VERSION: &str = "command/0.1";

/// Maximum nesting/size of a batch (resource budget for hostile journals).
pub const MAX_BATCH_COMMANDS: usize = 1_000;

/// Where a moved anchor goes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum MoveTarget {
    Absolute { position: Point2 },
    Delta { delta: Vector2 },
}

/// What happens to cubic control points adjacent to a moved anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlPointPolicy {
    /// Controls stay where they are (curve shape changes near the anchor).
    Keep,
    /// Adjacent controls move with the anchor (tangent directions preserved).
    TranslateAdjacent,
}

/// The typed operations the kernel accepts. Unknown `type` values are rejected
/// at parse time (allowlist, M1-080: "rejects unknown operation types").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CommandKind {
    /// Change a piece's editable display name (semantic metadata).
    RenamePiece { piece_id: PieceId, name: String },
    /// Move a semantic anchor (P1-016). Topology-preserving: see `engine` docs
    /// for the anchor-remapping contract.
    MoveAnchor {
        piece_id: PieceId,
        anchor_id: AnchorId,
        target: MoveTarget,
        control_policy: ControlPointPolicy,
    },
    /// Several commands applied as one atomic multi-piece transaction.
    Batch { commands: Vec<CommandKind> },
}

impl CommandKind {
    /// Stable operation identifier used in events and the command registry.
    pub fn operation_id(&self) -> &'static str {
        match self {
            CommandKind::RenamePiece { .. } => "piece.rename",
            CommandKind::MoveAnchor { .. } => "anchor.move",
            CommandKind::Batch { .. } => "transaction.batch",
        }
    }
}

/// Envelope: identity, schema version, actor and operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DomainCommand {
    pub command_id: CommandId,
    pub schema_version: String,
    pub issued_by: ActorId,
    pub kind: CommandKind,
}

impl DomainCommand {
    pub fn new(command_id: CommandId, issued_by: ActorId, kind: CommandKind) -> Self {
        Self {
            command_id,
            schema_version: COMMAND_SCHEMA_VERSION.into(),
            issued_by,
            kind,
        }
    }
}
