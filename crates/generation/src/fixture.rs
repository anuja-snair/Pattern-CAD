//! The Phase 1 synthetic mock trouser fixture set (P1-029).
//!
//! Everything here is `SYNTHETIC_NOT_FOR_PRODUCTION` pipeline evidence.
//! `fixtures/mock_trouser/` is generated from these functions and verified
//! byte-for-byte by tests; regenerate deliberately with `UPDATE_GOLDEN=1`.

use pattern_domain::ToleranceProfile;
use pattern_mtm::synthetic;
use pattern_mtm::{BlockTemplateManifest, CatalogueEntry};
use pattern_pattx::{package_bytes, sha256_hex, PackageExtras, WriteOptions};

pub const FIXTURE_CREATED_AT: &str = "2026-10-11T00:00:00Z";

/// Deterministic `.pattx` bytes of the mock trouser base block.
pub fn base_pattx() -> Vec<u8> {
    package_bytes(
        &synthetic::mock_trouser_base(),
        &PackageExtras::default(),
        &ToleranceProfile::synthetic_dev(),
        &WriteOptions {
            created_at: FIXTURE_CREATED_AT.into(),
        },
    )
    .expect("mock trouser base is saveable")
}

/// Block manifest bound to the exact base package bytes.
pub fn block_manifest() -> BlockTemplateManifest {
    let mut m = synthetic::block_manifest();
    m.base_pattx_sha256 = Some(sha256_hex(&base_pattx()));
    m
}

pub fn block_entry() -> CatalogueEntry {
    CatalogueEntry {
        manifest: block_manifest(),
        base: synthetic::mock_trouser_base(),
    }
}

use crate::pipeline::Catalogues;
use crate::plan::*;
use pattern_alterations::RuleCatalogue;
use pattern_domain::{DeterministicIdSource, PlanId, RecipeId, RevisionId};
use pattern_mtm::{BlockCatalogue, MeasurementRegistry, PomDefinition, StyleRegistry};
use pattern_recipes::MOCK_TROUSER_RECIPE;
use std::collections::BTreeMap;

/// Owned catalogue set for the synthetic slice.
pub struct SyntheticWorld {
    pub measurements: MeasurementRegistry,
    pub styles: StyleRegistry,
    pub blocks: BlockCatalogue,
    pub recipes: BTreeMap<(RecipeId, RevisionId), String>,
    pub rules: RuleCatalogue,
    pub poms: Vec<PomDefinition>,
    pub tolerance: ToleranceProfile,
}

impl SyntheticWorld {
    pub fn new() -> Self {
        let measurements = MeasurementRegistry::synthetic_phase1();
        let mut blocks = BlockCatalogue::default();
        blocks
            .register(block_entry(), &measurements)
            .expect("synthetic block registers");
        let r = synthetic::recipe_ref();
        Self {
            measurements,
            styles: StyleRegistry::trouser_phase1(),
            blocks,
            recipes: BTreeMap::from([((r.id, r.revision_id), MOCK_TROUSER_RECIPE.to_owned())]),
            rules: pattern_alterations::synthetic::catalogue(),
            poms: pattern_mtm::synthetic_poms(),
            tolerance: ToleranceProfile::synthetic_dev(),
        }
    }

    pub fn catalogues(&self) -> Catalogues<'_> {
        Catalogues {
            measurements: &self.measurements,
            styles: &self.styles,
            blocks: &self.blocks,
            recipes: &self.recipes,
            rules: &self.rules,
            poms: &self.poms,
            tolerance: &self.tolerance,
        }
    }
}

impl Default for SyntheticWorld {
    fn default() -> Self {
        Self::new()
    }
}

/// AI-disabled deterministic plan: the block's recipe plus one synthetic rule.
pub fn deterministic_plan() -> PatternGenerationPlan {
    let world = SyntheticWorld::new();
    let block = block_manifest();
    let (centre, _, _) = pattern_alterations::synthetic::rule_ids();
    let rule = world.rules.get(centre).expect("synthetic rule");
    let body = synthetic::body_profile();
    let style = synthetic::style_spec();
    PatternGenerationPlan {
        plan_id: PlanId::generate(&mut DeterministicIdSource::new("mock-trouser-plan")),
        schema_version: PLAN_SCHEMA_VERSION.into(),
        tenant_id: body.tenant_id,
        body_profile_revision_id: body.revision_id,
        style_spec_revision_id: style.revision_id,
        block: BlockRef {
            id: block.block_id,
            revision_id: block.revision_id,
        },
        recipe: RecipeRefJson {
            id: block.recipe_ref.id,
            revision_id: block.recipe_ref.revision_id,
        },
        alterations: vec![PlannedAlteration {
            rule: RuleRefJson {
                id: rule.rule_id,
                revision_id: rule.revision_id,
            },
            parameters: pattern_alterations::Parameters::from([(
                "shift".to_string(),
                serde_json::json!(4.0),
            )]),
            reason: "SYNTHETIC: exercises rule ordering and limits".into(),
            evidence_refs: vec![],
        }],
        retrieved_fit_case_refs: vec![],
        warnings: vec![],
        status: PlanStatus::Validated,
        provenance: PlanProvenance {
            model_provider: "none".into(),
            model_id: "deterministic".into(),
            prompt_version: "none".into(),
            created_at: FIXTURE_CREATED_AT.into(),
        },
    }
}
