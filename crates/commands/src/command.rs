//! Serialisable command envelope.

use pattern_domain::{ActorId, CommandId, PieceId};
use serde::{Deserialize, Serialize};

pub const COMMAND_SCHEMA_VERSION: &str = "command/0.1";

/// Maximum nesting/size of a batch (resource budget for hostile journals).
pub const MAX_BATCH_COMMANDS: usize = 1_000;

/// The typed operations the kernel accepts. Unknown `type` values are rejected
/// at parse time (allowlist, M1-080: "rejects unknown operation types").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CommandKind {
    /// Change a piece's editable display name (semantic metadata).
    RenamePiece { piece_id: PieceId, name: String },
    /// Several commands applied as one atomic multi-piece transaction.
    Batch { commands: Vec<CommandKind> },
}

impl CommandKind {
    /// Stable operation identifier used in events and the command registry.
    pub fn operation_id(&self) -> &'static str {
        match self {
            CommandKind::RenamePiece { .. } => "piece.rename",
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
