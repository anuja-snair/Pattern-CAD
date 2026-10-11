//! Compile evaluated recipe steps to allowlisted kernel commands (P1-026).
//!
//! Semantic references (`piece_code.anchor_code`) are resolved against the
//! base pattern to stable IDs; every step becomes one `move_anchor` command
//! with a delta target. Command IDs come from an explicit `IdSource`, so the
//! same inputs always compile to byte-identical commands.

use crate::ast::Policy;
use crate::eval::EvaluatedStep;
use pattern_commands::{CommandKind, ControlPointPolicy, DomainCommand, MoveTarget};
use pattern_domain::{ActorId, AnchorId, CommandId, IdSource, PatternProject, PieceId, Vector2};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CompileError {
    #[error("step {step}: no piece with code '{piece}'")]
    UnknownPiece { step: String, piece: String },
    #[error("step {step}: piece code '{piece}' is ambiguous")]
    AmbiguousPiece { step: String, piece: String },
    #[error("step {step}: piece '{piece}' has no anchor '{anchor}'")]
    UnknownAnchor {
        step: String,
        piece: String,
        anchor: String,
    },
    #[error("step {step}: delta is not finite")]
    NonFinite { step: String },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CompiledStep {
    pub step_id: String,
    pub piece_id: PieceId,
    pub anchor_id: AnchorId,
    pub dx_mm: f64,
    pub dy_mm: f64,
    #[serde(skip)]
    pub command: DomainCommand,
}

pub fn compile(
    steps: &[EvaluatedStep],
    base: &PatternProject,
    ids: &mut dyn IdSource,
    actor: ActorId,
) -> Result<Vec<CompiledStep>, CompileError> {
    steps
        .iter()
        .map(|s| {
            let mut pieces = base.pieces.iter().filter(|p| p.piece_code == s.piece_code);
            let piece = pieces.next().ok_or_else(|| CompileError::UnknownPiece {
                step: s.step_id.clone(),
                piece: s.piece_code.clone(),
            })?;
            if pieces.next().is_some() {
                return Err(CompileError::AmbiguousPiece {
                    step: s.step_id.clone(),
                    piece: s.piece_code.clone(),
                });
            }
            let anchor = piece
                .anchors
                .iter()
                .find(|a| a.semantic_code.as_deref() == Some(s.anchor_code.as_str()))
                .ok_or_else(|| CompileError::UnknownAnchor {
                    step: s.step_id.clone(),
                    piece: s.piece_code.clone(),
                    anchor: s.anchor_code.clone(),
                })?;
            let delta = Vector2::new(s.dx_mm, s.dy_mm).map_err(|_| CompileError::NonFinite {
                step: s.step_id.clone(),
            })?;
            let command = DomainCommand::new(
                CommandId::generate(ids),
                actor,
                CommandKind::MoveAnchor {
                    piece_id: piece.piece_id,
                    anchor_id: anchor.anchor_id,
                    target: MoveTarget::Delta { delta },
                    control_policy: match s.policy {
                        Policy::Keep => ControlPointPolicy::Keep,
                        Policy::TranslateAdjacent => ControlPointPolicy::TranslateAdjacent,
                    },
                },
            );
            Ok(CompiledStep {
                step_id: s.step_id.clone(),
                piece_id: piece.piece_id,
                anchor_id: anchor.anchor_id,
                dx_mm: s.dx_mm,
                dy_mm: s.dy_mm,
                command,
            })
        })
        .collect()
}

/// The Phase 1 synthetic mock trouser recipe source.
pub const MOCK_TROUSER_RECIPE: &str =
    include_str!("../../../fixtures/mock_trouser/mock_trouser_phase1.recipe");
