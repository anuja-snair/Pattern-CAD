//! Block-template catalogue manifest (P1-024; M2-040).
//!
//! A `BlockTemplate` is a versioned domain asset: manifest + base CGDM project.
//! Approved blocks are immutable: re-registering an existing (block, revision)
//! with different content is refused. Synthetic blocks can never be approved.

use crate::authority::Authority;
use crate::body::{BodyProfile, Issue};
use crate::measurement::MeasurementRegistry;
use crate::style::GarmentFamily;
use pattern_domain::{
    BlockId, PatternProject, RecipeId, RestrictionLabel, RevisionId, RightsRecordId, RuleId,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const BLOCK_TEMPLATE_SCHEMA_VERSION: &str = "block-template/0.1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftingMethod {
    pub method_id: String,
    pub version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasurementRange {
    pub minimum_mm: f64,
    pub maximum_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeRef {
    pub id: RecipeId,
    pub revision_id: RevisionId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleRef {
    pub id: RuleId,
    pub revision_id: RevisionId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockStatus {
    Draft,
    Candidate,
    Approved,
    Deprecated,
    Superseded,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockTemplateManifest {
    pub block_id: BlockId,
    pub revision_id: RevisionId,
    pub schema_version: String,
    /// `global` or a tenant UUID.
    pub tenant_scope: String,
    pub garment_family: GarmentFamily,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    pub drafting_method: DraftingMethod,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub supported_measurement_ranges: BTreeMap<String, MeasurementRange>,
    pub required_measurements: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional_measurements: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit_category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ease_policy_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fabric_assumptions: Vec<String>,
    pub recipe_ref: RecipeRef,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub compatible_rule_set_refs: Vec<RuleRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pom_codes: Vec<String>,
    pub status: BlockStatus,
    pub rights_record_id: RightsRecordId,
    /// Additive field (ADR-0002): restriction labels, e.g. SYNTHETIC_NOT_FOR_PRODUCTION.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub restriction_labels: Vec<RestrictionLabel>,
    /// Additive field (ADR-0002): SHA-256 of the base `.pattx` package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_pattx_sha256: Option<String>,
}

impl BlockTemplateManifest {
    pub fn is_synthetic(&self) -> bool {
        self.restriction_labels
            .contains(&RestrictionLabel::SyntheticNotForProduction)
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CatalogueError {
    #[error("block {block}: {detail}")]
    Invalid { block: String, detail: String },
    #[error("block {0} revision already registered with different content (approved assets are immutable)")]
    Immutable(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CatalogueEntry {
    pub manifest: BlockTemplateManifest,
    pub base: PatternProject,
}

#[derive(Debug, Clone, Default)]
pub struct BlockCatalogue {
    entries: BTreeMap<(BlockId, RevisionId), CatalogueEntry>,
}

fn invalid(m: &BlockTemplateManifest, detail: impl Into<String>) -> CatalogueError {
    CatalogueError::Invalid {
        block: m.block_id.to_string(),
        detail: detail.into(),
    }
}

/// Validate a manifest + base pair against a measurement registry.
pub fn validate_entry(
    e: &CatalogueEntry,
    registry: &MeasurementRegistry,
) -> Result<(), CatalogueError> {
    let m = &e.manifest;
    if m.schema_version != BLOCK_TEMPLATE_SCHEMA_VERSION {
        return Err(invalid(m, "unsupported schema_version"));
    }
    if m.required_measurements.is_empty() {
        return Err(invalid(m, "required_measurements must not be empty"));
    }
    for code in m
        .required_measurements
        .iter()
        .chain(&m.optional_measurements)
    {
        let def = registry
            .get(code)
            .ok_or_else(|| invalid(m, format!("measurement '{code}' is not in the registry")))?;
        if !def.applies_to.iter().any(|g| g == m.garment_family.code()) {
            return Err(invalid(
                m,
                format!("measurement '{code}' does not apply to this garment"),
            ));
        }
    }
    for (code, r) in &m.supported_measurement_ranges {
        if !m.required_measurements.contains(code) && !m.optional_measurements.contains(code) {
            return Err(invalid(
                m,
                format!("range for undeclared measurement '{code}'"),
            ));
        }
        if !(r.minimum_mm.is_finite()
            && r.maximum_mm.is_finite()
            && 0.0 < r.minimum_mm
            && r.minimum_mm < r.maximum_mm)
        {
            return Err(invalid(
                m,
                format!("range for '{code}' must satisfy 0 < minimum < maximum"),
            ));
        }
        if let Some(p) = registry.get(code).and_then(|d| d.plausible_range) {
            if r.minimum_mm < p.minimum_mm || r.maximum_mm > p.maximum_mm {
                return Err(invalid(
                    m,
                    format!("range for '{code}' exceeds the registry plausible range"),
                ));
            }
        }
    }
    if m.is_synthetic() && m.status == BlockStatus::Approved {
        return Err(invalid(m, "a synthetic block can never be approved"));
    }
    if registry.authority != Authority::SmeApproved && m.status == BlockStatus::Approved {
        return Err(invalid(
            m,
            "approved blocks require an SME-approved measurement registry",
        ));
    }
    e.base
        .check_integrity()
        .map_err(|err| invalid(m, format!("base pattern: {err}")))?;
    if e.base.is_synthetic() != m.is_synthetic() {
        return Err(invalid(
            m,
            "manifest and base pattern disagree on the synthetic restriction",
        ));
    }
    if !e
        .base
        .garment_models
        .iter()
        .all(|g| g.garment_family == m.garment_family.code())
    {
        return Err(invalid(
            m,
            "base pattern garment family differs from the manifest",
        ));
    }
    Ok(())
}

impl BlockCatalogue {
    pub fn register(
        &mut self,
        entry: CatalogueEntry,
        registry: &MeasurementRegistry,
    ) -> Result<(), CatalogueError> {
        validate_entry(&entry, registry)?;
        let key = (entry.manifest.block_id, entry.manifest.revision_id);
        match self.entries.get(&key) {
            Some(existing) if existing == &entry => Ok(()),
            Some(_) => Err(CatalogueError::Immutable(key.0.to_string())),
            None => {
                self.entries.insert(key, entry);
                Ok(())
            }
        }
    }

    pub fn get(&self, block: BlockId, revision: RevisionId) -> Option<&CatalogueEntry> {
        self.entries.get(&(block, revision))
    }

    /// Usable blocks for a garment family: approved before candidate,
    /// then by block ID (deterministic). Draft/deprecated/superseded excluded.
    pub fn candidates(&self, family: GarmentFamily) -> Vec<&CatalogueEntry> {
        let mut v: Vec<&CatalogueEntry> = self
            .entries
            .values()
            .filter(|e| e.manifest.garment_family == family)
            .filter(|e| {
                matches!(
                    e.manifest.status,
                    BlockStatus::Approved | BlockStatus::Candidate
                )
            })
            .collect();
        v.sort_by_key(|e| {
            (
                std::cmp::Reverse(e.manifest.status),
                e.manifest.block_id,
                e.manifest.revision_id,
            )
        });
        v
    }
}

/// Measurements outside the block's supported ranges (escalate, never clamp).
pub fn profile_range_issues(m: &BlockTemplateManifest, p: &BodyProfile) -> Vec<Issue> {
    let mut out = Vec::new();
    for (code, r) in &m.supported_measurement_ranges {
        if let Some(v) = p.value_mm(code) {
            if v < r.minimum_mm || v > r.maximum_mm {
                out.push(Issue {
                    rule_id: "M2.BLOCK.OUT_OF_RANGE",
                    code: code.clone(),
                    message: "measurement is outside the block's supported range".into(),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthetic;

    fn reg() -> MeasurementRegistry {
        MeasurementRegistry::synthetic_phase1()
    }

    #[test]
    fn synthetic_block_registers_and_resolves() {
        let mut c = BlockCatalogue::default();
        let e = synthetic::block_entry();
        c.register(e.clone(), &reg()).unwrap();
        c.register(e.clone(), &reg()).unwrap(); // idempotent
        let found = c.candidates(GarmentFamily::Trouser);
        assert_eq!(found.len(), 1);
        assert!(found[0].manifest.is_synthetic());
        assert!(c.candidates(GarmentFamily::Jacket).is_empty());
    }

    #[test]
    fn registered_revision_is_immutable() {
        let mut c = BlockCatalogue::default();
        let e = synthetic::block_entry();
        c.register(e.clone(), &reg()).unwrap();
        let mut changed = e;
        changed.manifest.fit_category = Some("other".into());
        assert!(matches!(
            c.register(changed, &reg()),
            Err(CatalogueError::Immutable(_))
        ));
    }

    #[test]
    fn synthetic_block_cannot_be_approved() {
        let mut e = synthetic::block_entry();
        e.manifest.status = BlockStatus::Approved;
        let err = validate_entry(&e, &reg()).unwrap_err().to_string();
        assert!(err.contains("synthetic"), "{err}");
    }

    #[test]
    fn restriction_must_match_base_and_measurements_must_exist() {
        let mut e = synthetic::block_entry();
        e.manifest.restriction_labels.clear();
        assert!(validate_entry(&e, &reg())
            .unwrap_err()
            .to_string()
            .contains("disagree"));
        let mut e = synthetic::block_entry();
        e.manifest.required_measurements.push("inseam".into());
        assert!(validate_entry(&e, &reg())
            .unwrap_err()
            .to_string()
            .contains("not in the registry"));
    }

    #[test]
    fn ranges_are_checked_against_registry() {
        let mut e = synthetic::block_entry();
        e.manifest.supported_measurement_ranges.insert(
            "synthetic_girth_a".into(),
            MeasurementRange {
                minimum_mm: 100.0,
                maximum_mm: 5000.0,
            },
        );
        assert!(validate_entry(&e, &reg())
            .unwrap_err()
            .to_string()
            .contains("plausible"));
    }

    #[test]
    fn out_of_range_profile_is_escalated() {
        let e = synthetic::block_entry();
        let mut p = synthetic::body_profile();
        assert!(profile_range_issues(&e.manifest, &p).is_empty());
        p.measurements[0].value_mm = 1900.0;
        assert_eq!(
            profile_range_issues(&e.manifest, &p)[0].rule_id,
            "M2.BLOCK.OUT_OF_RANGE"
        );
    }
}
