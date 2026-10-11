//! CGDM v0.1 project and garment roots (P1-011).
//!
//! ```text
//! PatternProject
//!   project_id, schema_version, tenant_id, revision_id, status
//!   garment_models[], materials[], pieces[], provenance, extensions
//! GarmentModel
//!   model_id, style_code, garment_family, base_size, piece_ids[]
//! ```
//!
//! Pieces are stored once at project level (sorted by `piece_id`) and
//! referenced from garment models by ID. In `.pattx` each piece is written to
//! `pieces/<piece-id>.json`; `model.json` holds everything else.

use crate::ids::{ActorId, MaterialId, ModelId, PieceId, ProjectId, RevisionId, TenantId};
use crate::piece::PatternPiece;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The CGDM schema version implemented by this crate.
pub const CGDM_SCHEMA_VERSION: &str = "cgdm/0.1";

/// Restriction carried by every Phase 1 synthetic asset.
pub const SYNTHETIC_NOT_FOR_PRODUCTION: &str = "SYNTHETIC_NOT_FOR_PRODUCTION";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ModelError {
    #[error("unsupported schema_version '{0}' (expected {CGDM_SCHEMA_VERSION})")]
    SchemaVersion(String),
    #[error("duplicate {kind} id {id}")]
    DuplicateId { kind: &'static str, id: String },
    #[error("{owner} references unknown {kind} {id}")]
    DanglingReference {
        owner: String,
        kind: &'static str,
        id: String,
    },
    #[error("piece {0} is not assigned to any garment model")]
    OrphanPiece(String),
    #[error("piece {0} is assigned to more than one garment model")]
    PieceInSeveralModels(String),
    #[error("pieces must be stored sorted by piece_id")]
    PiecesNotSorted,
    #[error("invalid code '{value}' for {field}: {rule}")]
    InvalidCode {
        field: &'static str,
        value: String,
        rule: &'static str,
    },
    #[error("invalid extension key '{0}': must match x-<namespace>.<name>")]
    InvalidExtensionKey(String),
    #[error("restriction label '{0}' may not be removed")]
    RestrictionRemoved(String),
    #[error("piece {piece}: {detail}")]
    Piece { piece: String, detail: String },
}

/// Project lifecycle (FND-030). Entering `ProductionReady` requires Pattern SME
/// approval outside the kernel and is impossible for synthetic assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleStatus {
    Working,
    Submitted,
    Approved,
    ProductionReady,
    Superseded,
    Rejected,
}

/// Machine-checkable restriction labels. Unknown labels are rejected so a typo
/// can never silently drop a restriction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RestrictionLabel {
    #[serde(rename = "SYNTHETIC_NOT_FOR_PRODUCTION")]
    SyntheticNotForProduction,
}

impl fmt::Display for RestrictionLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RestrictionLabel::SyntheticNotForProduction => {
                f.write_str(SYNTHETIC_NOT_FOR_PRODUCTION)
            }
        }
    }
}

/// How an asset came into being.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceSource {
    SyntheticFixture,
    ManualDrafting,
    DeterministicGeneration,
    Import,
    Migration,
}

/// Provenance attached to projects and pieces. Derived artifacts list every
/// exact input revision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub source: ProvenanceSource,
    pub created_by: ActorId,
    pub engine_version: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_revisions: Vec<RevisionId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub restriction_labels: Vec<RestrictionLabel>,
}

/// Unknown-but-safe extension data. Keys must be namespaced (`x-vendor.name`) so
/// they never collide with future CGDM fields; values round-trip untouched.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ExtensionMap(pub BTreeMap<String, serde_json::Value>);

impl ExtensionMap {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn validate(&self) -> Result<(), ModelError> {
        for key in self.0.keys() {
            let ok = key
                .strip_prefix("x-")
                .and_then(|r| r.split_once('.'))
                .is_some_and(|(ns, name)| {
                    is_code(ns)
                        && !name.is_empty()
                        && name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                });
            if !ok {
                return Err(ModelError::InvalidExtensionKey(key.clone()));
            }
        }
        Ok(())
    }
}

/// Lowercase machine code: `^[a-z][a-z0-9_]{0,63}$`.
pub fn is_code(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub(crate) fn check_code(field: &'static str, value: &str) -> Result<(), ModelError> {
    if is_code(value) {
        Ok(())
    } else {
        Err(ModelError::InvalidCode {
            field,
            value: value.to_owned(),
            rule: "^[a-z][a-z0-9_]{0,63}$",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialDefinition {
    pub material_id: MaterialId,
    pub code: String,
    /// Editable display name; never used as a key.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GarmentModel {
    pub model_id: ModelId,
    pub style_code: String,
    pub garment_family: String,
    /// Size label of the base block (opaque text; grading is a later phase).
    pub base_size: String,
    pub piece_ids: Vec<PieceId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternProject {
    pub project_id: ProjectId,
    pub schema_version: String,
    pub tenant_id: TenantId,
    pub revision_id: RevisionId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_revision_id: Option<RevisionId>,
    pub status: LifecycleStatus,
    pub name: String,
    pub garment_models: Vec<GarmentModel>,
    pub materials: Vec<MaterialDefinition>,
    pub pieces: Vec<PatternPiece>,
    pub provenance: Provenance,
    #[serde(default, skip_serializing_if = "ExtensionMap::is_empty")]
    pub extensions: ExtensionMap,
}

impl PatternProject {
    pub fn is_synthetic(&self) -> bool {
        self.provenance
            .restriction_labels
            .contains(&RestrictionLabel::SyntheticNotForProduction)
    }

    pub fn piece(&self, id: PieceId) -> Option<&PatternPiece> {
        self.pieces
            .binary_search_by(|p| p.piece_id.cmp(&id))
            .ok()
            .map(|i| &self.pieces[i])
    }

    pub fn piece_mut(&mut self, id: PieceId) -> Option<&mut PatternPiece> {
        match self.pieces.binary_search_by(|p| p.piece_id.cmp(&id)) {
            Ok(i) => Some(&mut self.pieces[i]),
            Err(_) => None,
        }
    }

    /// Restore canonical ordering (pieces by ID). Call after constructing.
    pub fn normalise(&mut self) {
        self.pieces.sort_by_key(|p| p.piece_id);
    }

    /// Structural integrity: schema version, unique IDs, references, codes,
    /// extension keys and every piece's own semantic integrity. Contains no
    /// geometry checks (see `pattern_geometry` / `pattern_validation`).
    pub fn check_integrity(&self) -> Result<(), ModelError> {
        if self.schema_version != CGDM_SCHEMA_VERSION {
            return Err(ModelError::SchemaVersion(self.schema_version.clone()));
        }
        self.extensions.validate()?;
        let mut materials = BTreeSet::new();
        for m in &self.materials {
            check_code("material.code", &m.code)?;
            if !materials.insert(m.material_id) {
                return Err(ModelError::DuplicateId {
                    kind: "material",
                    id: m.material_id.to_string(),
                });
            }
        }
        if !self
            .pieces
            .windows(2)
            .all(|w| w[0].piece_id < w[1].piece_id)
        {
            // Strictly increasing also proves uniqueness.
            let mut seen = BTreeSet::new();
            for p in &self.pieces {
                if !seen.insert(p.piece_id) {
                    return Err(ModelError::DuplicateId {
                        kind: "piece",
                        id: p.piece_id.to_string(),
                    });
                }
            }
            return Err(ModelError::PiecesNotSorted);
        }
        let piece_ids: BTreeSet<PieceId> = self.pieces.iter().map(|p| p.piece_id).collect();
        let mut assigned = BTreeSet::new();
        let mut models = BTreeSet::new();
        for g in &self.garment_models {
            if !models.insert(g.model_id) {
                return Err(ModelError::DuplicateId {
                    kind: "garment_model",
                    id: g.model_id.to_string(),
                });
            }
            check_code("garment_model.style_code", &g.style_code)?;
            check_code("garment_model.garment_family", &g.garment_family)?;
            for pid in &g.piece_ids {
                if !piece_ids.contains(pid) {
                    return Err(ModelError::DanglingReference {
                        owner: format!("garment_model {}", g.model_id),
                        kind: "piece",
                        id: pid.to_string(),
                    });
                }
                if !assigned.insert(*pid) {
                    return Err(ModelError::PieceInSeveralModels(pid.to_string()));
                }
            }
        }
        for p in &self.pieces {
            if !assigned.contains(&p.piece_id) {
                return Err(ModelError::OrphanPiece(p.piece_id.to_string()));
            }
            if !materials.contains(&p.material_ref) {
                return Err(ModelError::DanglingReference {
                    owner: format!("piece {}", p.piece_id),
                    kind: "material",
                    id: p.material_ref.to_string(),
                });
            }
            if self.is_synthetic()
                && !p
                    .provenance
                    .restriction_labels
                    .contains(&RestrictionLabel::SyntheticNotForProduction)
            {
                return Err(ModelError::RestrictionRemoved(format!(
                    "{SYNTHETIC_NOT_FOR_PRODUCTION} on piece {}",
                    p.piece_id
                )));
            }
            p.check_integrity().map_err(|detail| ModelError::Piece {
                piece: p.piece_id.to_string(),
                detail,
            })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthetic::Fx;

    #[test]
    fn synthetic_project_is_valid_and_round_trips() {
        let p = Fx::new("p1-011").project();
        p.check_integrity().unwrap();
        assert!(p.is_synthetic());
        let json = serde_json::to_string(&p).unwrap();
        let back: PatternProject = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);
        assert_eq!(serde_json::to_string(&back).unwrap(), json, "byte-stable");
    }

    #[test]
    fn rejects_wrong_schema_version() {
        let mut p = Fx::new("a").project();
        p.schema_version = "cgdm/9.9".into();
        assert!(matches!(
            p.check_integrity(),
            Err(ModelError::SchemaVersion(_))
        ));
    }

    #[test]
    fn rejects_dangling_and_orphan_pieces() {
        let mut fx = Fx::new("b");
        let mut p = fx.project();
        let ghost = PieceId::generate(&mut fx.ids);
        p.garment_models[0].piece_ids.push(ghost);
        assert!(matches!(
            p.check_integrity(),
            Err(ModelError::DanglingReference { .. })
        ));

        let mut p = fx.project();
        p.garment_models[0].piece_ids.pop();
        assert!(matches!(
            p.check_integrity(),
            Err(ModelError::OrphanPiece(_))
        ));
    }

    #[test]
    fn rejects_duplicate_and_unsorted_pieces() {
        let mut p = Fx::new("c").project();
        p.pieces.reverse();
        assert_eq!(p.check_integrity(), Err(ModelError::PiecesNotSorted));
        let mut p = Fx::new("c").project();
        let dup = p.pieces[0].clone();
        p.pieces.insert(0, dup);
        assert!(matches!(
            p.check_integrity(),
            Err(ModelError::DuplicateId { kind: "piece", .. })
        ));
    }

    #[test]
    fn rejects_unknown_material_and_bad_codes() {
        let mut fx = Fx::new("d");
        let mut p = fx.project();
        p.pieces[0].material_ref = MaterialId::generate(&mut fx.ids);
        assert!(matches!(
            p.check_integrity(),
            Err(ModelError::DanglingReference {
                kind: "material",
                ..
            })
        ));
        let mut p = fx.project();
        p.garment_models[0].garment_family = "Trouser!".into();
        assert!(matches!(
            p.check_integrity(),
            Err(ModelError::InvalidCode { .. })
        ));
    }

    #[test]
    fn synthetic_restriction_cannot_be_dropped_from_pieces() {
        let mut p = Fx::new("e").project();
        p.pieces[0].provenance.restriction_labels.clear();
        assert!(matches!(
            p.check_integrity(),
            Err(ModelError::RestrictionRemoved(_))
        ));
    }

    #[test]
    fn unknown_restriction_label_is_rejected_at_parse() {
        let p = Fx::new("f").project();
        let json = serde_json::to_string(&p).unwrap().replace(
            r#""restriction_labels":["SYNTHETIC_NOT_FOR_PRODUCTION"]"#,
            r#""restriction_labels":["SYNTHETIC_NOT_FOR_PRODUCTON"]"#,
        );
        assert!(json.contains("PRODUCTON"));
        assert!(serde_json::from_str::<PatternProject>(&json).is_err());
    }

    #[test]
    fn extensions_round_trip_and_are_namespaced() {
        let mut p = Fx::new("g").project();
        p.extensions.0.insert(
            "x-acme.cutting_room_note".into(),
            serde_json::json!({"keep": [1, 2]}),
        );
        p.check_integrity().unwrap();
        let back: PatternProject =
            serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.extensions, p.extensions);
        p.extensions.0.insert("name".into(), serde_json::json!(1));
        assert!(matches!(
            p.check_integrity(),
            Err(ModelError::InvalidExtensionKey(_))
        ));
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let p = Fx::new("h").project();
        let mut v = serde_json::to_value(&p).unwrap();
        v["canvas_zoom_px"] = serde_json::json!(3);
        assert!(serde_json::from_value::<PatternProject>(v).is_err());
    }

    #[test]
    fn piece_rules() {
        let mut p = Fx::new("i").project();
        p.pieces[0].cut_quantity = 0;
        assert!(matches!(p.check_integrity(), Err(ModelError::Piece { .. })));
        let mut p = Fx::new("i").project();
        p.pieces[0].cut_quantity = 3;
        assert!(matches!(p.check_integrity(), Err(ModelError::Piece { .. })));
    }
}

#[cfg(test)]
mod golden {
    use crate::synthetic::Fx;

    /// The committed contract fixture is exactly what the Rust types serialise.
    /// Regenerate deliberately with `UPDATE_GOLDEN=1 cargo test -p pattern_domain`.
    #[test]
    fn synthetic_project_matches_contract_fixture() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/contracts/cgdm-pattern-project-0.1/valid/synthetic_two_piece.json"
        );
        let project = Fx::new("cgdm-golden").project();
        let mut text = serde_json::to_string_pretty(&project).unwrap();
        text.push('\n');
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
            std::fs::write(path, &text).unwrap();
        }
        let committed = std::fs::read_to_string(path).expect("golden fixture present");
        assert_eq!(committed, text, "golden drift: CGDM serialisation changed");
    }
}
