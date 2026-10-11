//! PatternGenerationPlan / PatternGenerationReport types (Phase 0 schemas).

use pattern_alterations::Parameters;
use pattern_domain::{
    BlockId, PlanId, RecipeId, ReportId, RestrictionLabel, RevisionId, RuleId, TenantId,
};
use serde::{Deserialize, Serialize};

pub const PLAN_SCHEMA_VERSION: &str = "generation-plan/0.1";
pub const REPORT_SCHEMA_VERSION: &str = "generation-report/0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockRef {
    pub id: BlockId,
    pub revision_id: RevisionId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeRefJson {
    pub id: RecipeId,
    pub revision_id: RevisionId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleRefJson {
    pub id: RuleId,
    pub revision_id: RevisionId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedAlteration {
    pub rule: RuleRefJson,
    pub parameters: Parameters,
    pub reason: String,
    pub evidence_refs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    Draft,
    NeedsClarification,
    Validated,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProvenance {
    pub model_provider: String,
    pub model_id: String,
    pub prompt_version: String,
    pub created_at: String,
}

/// A plan references existing revisions by ID only; it can never carry
/// coordinates or formulas (the schema and `deny_unknown_fields` forbid it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternGenerationPlan {
    pub plan_id: PlanId,
    pub schema_version: String,
    pub tenant_id: TenantId,
    pub body_profile_revision_id: RevisionId,
    pub style_spec_revision_id: RevisionId,
    pub block: BlockRef,
    pub recipe: RecipeRefJson,
    pub alterations: Vec<PlannedAlteration>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retrieved_fit_case_refs: Vec<RuleRefJson>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    pub status: PlanStatus,
    pub provenance: PlanProvenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Applied,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppliedStep {
    pub step_id: String,
    pub source_ref: String,
    pub status: StepStatus,
    pub affected_object_ids: Vec<String>,
    pub before_pom: std::collections::BTreeMap<String, f64>,
    pub after_pom: std::collections::BTreeMap<String, f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    Failed,
    WorkingRevisionCreated,
    ReviewRequired,
    Approved,
    ProductionReady,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternGenerationReport {
    pub report_id: ReportId,
    pub schema_version: String,
    pub tenant_id: TenantId,
    pub plan_id: PlanId,
    pub engine_version: String,
    pub tolerance_profile_id: String,
    pub output_pattern_revision_id: RevisionId,
    pub applied_steps: Vec<AppliedStep>,
    pub validation_report_id: ReportId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    pub status: ReportStatus,
    pub created_at: String,
    /// Additive field (ADR-0002).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub restriction_labels: Vec<RestrictionLabel>,
}
