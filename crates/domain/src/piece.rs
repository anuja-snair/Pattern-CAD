//! CGDM v0.1 pattern piece.

use crate::ids::{MaterialId, PieceId, RevisionId};
use crate::model::{check_code, ExtensionMap, Provenance};
use serde::{Deserialize, Serialize};

/// Whether and how a piece is cut mirrored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MirrorPolicy {
    /// Cut exactly as drawn.
    None,
    /// Cut as a left/right pair (one drawn, one mirrored).
    Pair,
    /// Drawn as half; unfolded about a fold line when cut.
    OnFold,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternPiece {
    pub piece_id: PieceId,
    pub revision_id: RevisionId,
    /// Editable display name; never a key (FND-030).
    pub name: String,
    /// Stable machine code, e.g. `front`, `back`.
    pub piece_code: String,
    pub material_ref: MaterialId,
    pub cut_quantity: u16,
    pub mirror_policy: MirrorPolicy,
    pub provenance: Provenance,
    #[serde(default, skip_serializing_if = "ExtensionMap::is_empty")]
    pub extensions: ExtensionMap,
}

impl PatternPiece {
    /// Piece-local integrity (no geometry). Returns a human-readable reason.
    pub fn check_integrity(&self) -> Result<(), String> {
        check_code("piece_code", &self.piece_code).map_err(|e| e.to_string())?;
        if self.name.trim().is_empty() || self.name.len() > 200 {
            return Err("name must be 1..=200 characters".into());
        }
        if self.cut_quantity == 0 {
            return Err("cut_quantity must be >= 1".into());
        }
        if self.mirror_policy == MirrorPolicy::Pair && !self.cut_quantity.is_multiple_of(2) {
            return Err("mirror_policy 'pair' requires an even cut_quantity".into());
        }
        self.extensions.validate().map_err(|e| e.to_string())?;
        Ok(())
    }
}
