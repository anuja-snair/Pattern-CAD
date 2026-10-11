//! Plan validation and deterministic execution (P1-030; M2-090, M2-130).

use crate::plan::*;
use pattern_alterations::{evaluate_rule, order_rules, RuleCatalogue};
use pattern_commands::Engine;
use pattern_domain::{
    ActorId, IdSource, PatternProject, ProjectId, ProvenanceSource, RecipeId, ReportId, RevisionId,
    ToleranceProfile,
};
use pattern_mtm::{
    measure_all, profile_range_issues, validate_body_profile, validate_style_spec, BlockCatalogue,
    BlockStatus, BodyProfile, GarmentContext, MeasurementRegistry, PomDefinition, StyleRegistry,
    StyleSpec,
};
use pattern_pattx::{package_bytes, PackageExtras, WriteOptions};
use pattern_recipes::{compile, evaluate, parse_recipe, EvaluatedStep, RecipeLimits};
use pattern_validation::{validate_project, ValidationLevel, ValidationReport};
use serde::Serialize;
use std::collections::BTreeMap;

pub const ENGINE_VERSION: &str = concat!("pattern-cad-kernel/", env!("CARGO_PKG_VERSION"));

/// Everything the planner validator and executor may consult. Nothing else.
pub struct Catalogues<'a> {
    pub measurements: &'a MeasurementRegistry,
    pub styles: &'a StyleRegistry,
    pub blocks: &'a BlockCatalogue,
    /// `(recipe id, revision)` → DSL source.
    pub recipes: &'a BTreeMap<(RecipeId, RevisionId), String>,
    pub rules: &'a RuleCatalogue,
    pub poms: &'a [PomDefinition],
    pub tolerance: &'a ToleranceProfile,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct PlanIssue {
    pub rule_id: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlanValidationReport {
    pub errors: Vec<PlanIssue>,
    pub clarifications: Vec<PlanIssue>,
}

impl PlanValidationReport {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty() && self.clarifications.is_empty()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GenerationError {
    #[error("plan is not valid: {0:?}")]
    InvalidPlan(PlanValidationReport),
    #[error("generation failed at {step}: {detail}")]
    Step { step: String, detail: String },
    #[error("packaging failed: {0}")]
    Package(String),
}

fn e(rule_id: &str, message: impl Into<String>) -> PlanIssue {
    PlanIssue {
        rule_id: rule_id.into(),
        message: message.into(),
    }
}

/// Decide whether a plan's references, compatibility and parameters are legal.
/// Module 3 may *propose* a plan; only this function accepts it (M2-130).
pub fn validate_plan(
    plan: &PatternGenerationPlan,
    body: &BodyProfile,
    style: &StyleSpec,
    c: &Catalogues<'_>,
) -> PlanValidationReport {
    let (mut errors, mut clar) = (Vec::new(), Vec::new());
    if plan.schema_version != PLAN_SCHEMA_VERSION {
        errors.push(e("M2.PLAN.SCHEMA_VERSION", "unsupported schema_version"));
    }
    if plan.status == PlanStatus::Rejected {
        errors.push(e("M2.PLAN.REJECTED", "plan was rejected"));
    }
    if body.tenant_id != plan.tenant_id || style.tenant_id != plan.tenant_id {
        errors.push(e(
            "M2.PLAN.TENANT",
            "plan, body profile and style must belong to the same tenant",
        ));
    }
    if body.revision_id != plan.body_profile_revision_id {
        errors.push(e(
            "M2.PLAN.BODY_REVISION",
            "plan references a different body-profile revision",
        ));
    }
    if style.revision_id != plan.style_spec_revision_id {
        errors.push(e(
            "M2.PLAN.STYLE_REVISION",
            "plan references a different style revision",
        ));
    }
    let Some(entry) = c.blocks.get(plan.block.id, plan.block.revision_id) else {
        errors.push(e(
            "M2.PLAN.BLOCK_UNKNOWN",
            "block revision is not in the authorised catalogue",
        ));
        return PlanValidationReport {
            errors,
            clarifications: clar,
        };
    };
    let m = &entry.manifest;
    if !matches!(m.status, BlockStatus::Approved | BlockStatus::Candidate) {
        errors.push(e("M2.PLAN.BLOCK_STATUS", "block is not usable"));
    }
    if m.garment_family != style.garment_family {
        errors.push(e(
            "M2.PLAN.GARMENT",
            "block and style garment families differ",
        ));
    }
    if let (Some(block_fit), Some(style_fit)) = (&m.fit_category, style.text("fit_category")) {
        if block_fit != style_fit {
            errors.push(e(
                "M2.PLAN.FIT_CATEGORY",
                "style fit category is not supported by this block",
            ));
        }
    }
    if (m.recipe_ref.id, m.recipe_ref.revision_id) != (plan.recipe.id, plan.recipe.revision_id) {
        errors.push(e(
            "M2.PLAN.RECIPE_MISMATCH",
            "recipe is not the block's recipe revision",
        ));
    }
    if !c
        .recipes
        .contains_key(&(plan.recipe.id, plan.recipe.revision_id))
    {
        errors.push(e(
            "M2.PLAN.RECIPE_UNKNOWN",
            "recipe revision is not in the authorised catalogue",
        ));
    }
    let ctx = GarmentContext {
        garment_family: m.garment_family.code().into(),
        block_required: m.required_measurements.clone(),
    };
    let body_report = validate_body_profile(body, c.measurements, &ctx, c.tolerance);
    errors.extend(
        body_report
            .errors
            .iter()
            .map(|i| e(i.rule_id, format!("{}: {}", i.code, i.message))),
    );
    clar.extend(
        body_report
            .clarifications
            .iter()
            .map(|i| e(i.rule_id, format!("{}: {}", i.code, i.message))),
    );
    let style_report = validate_style_spec(style, c.styles);
    errors.extend(
        style_report
            .errors
            .iter()
            .map(|i| e(i.rule_id, format!("{}: {}", i.code, i.message))),
    );
    clar.extend(
        style_report
            .clarifications
            .iter()
            .map(|i| e(i.rule_id, format!("{}: {}", i.code, i.message))),
    );
    errors.extend(
        profile_range_issues(m, body)
            .iter()
            .map(|i| e(i.rule_id, format!("{}: {}", i.code, i.message))),
    );
    let rule_ids: Vec<_> = plan.alterations.iter().map(|a| a.rule.id).collect();
    match order_rules(c.rules, &rule_ids, &m.drafting_method.method_id) {
        Err(err) => errors.push(e("M2.PLAN.RULES", err.to_string())),
        Ok(_) => {
            for a in &plan.alterations {
                let r = c.rules.get(a.rule.id).expect("ordered rules exist");
                if r.revision_id != a.rule.revision_id {
                    errors.push(e(
                        "M2.PLAN.RULE_REVISION",
                        format!("rule {} revision mismatch", a.rule.id),
                    ));
                } else if let Err(err) = evaluate_rule(c.rules, r, &a.parameters) {
                    errors.push(e("M2.PLAN.RULE_PARAMETERS", err.to_string()));
                }
            }
        }
    }
    errors.sort();
    errors.dedup();
    clar.sort();
    clar.dedup();
    PlanValidationReport {
        errors,
        clarifications: clar,
    }
}

/// Identities for the generated artifacts (explicit for deterministic replay).
#[derive(Debug, Clone, Copy)]
pub struct OutputIds {
    pub project_id: ProjectId,
    pub revision_id: RevisionId,
    pub report_id: ReportId,
    pub validation_report_id: ReportId,
}

impl OutputIds {
    pub fn generate(ids: &mut dyn IdSource) -> Self {
        Self {
            project_id: ProjectId::generate(ids),
            revision_id: RevisionId::generate(ids),
            report_id: ReportId::generate(ids),
            validation_report_id: ReportId::generate(ids),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GenerationOutput {
    pub project: PatternProject,
    pub report: PatternGenerationReport,
    pub validation: ValidationReport,
    pub pattx: Vec<u8>,
}

/// Validate, compile and execute a plan deterministically.
#[allow(clippy::too_many_arguments)]
pub fn generate(
    plan: &PatternGenerationPlan,
    body: &BodyProfile,
    style: &StyleSpec,
    c: &Catalogues<'_>,
    out: OutputIds,
    command_ids: &mut dyn IdSource,
    actor: ActorId,
    created_at: &str,
) -> Result<GenerationOutput, GenerationError> {
    let v = validate_plan(plan, body, style, c);
    if !v.is_valid() {
        return Err(GenerationError::InvalidPlan(v));
    }
    let entry = c
        .blocks
        .get(plan.block.id, plan.block.revision_id)
        .expect("validated");
    let fail = |step: &str, detail: String| GenerationError::Step {
        step: step.into(),
        detail,
    };

    // Working revision derived from the block's base, with full provenance.
    let mut project = entry.base.clone();
    project.project_id = out.project_id;
    project.revision_id = out.revision_id;
    project.parent_revision_id = None;
    project.tenant_id = plan.tenant_id;
    project.name = format!("Generated from block {}", entry.manifest.block_id);
    project.provenance.source = ProvenanceSource::DeterministicGeneration;
    project.provenance.created_by = actor;
    project.provenance.engine_version = ENGINE_VERSION.into();
    project.provenance.input_revisions = vec![
        entry.manifest.revision_id,
        entry.base.revision_id,
        plan.recipe.revision_id,
        body.revision_id,
        style.revision_id,
    ];
    project
        .provenance
        .input_revisions
        .extend(plan.alterations.iter().map(|a| a.rule.revision_id));

    // Recipe (base drafting) then ordered alteration rules.
    let source = &c.recipes[&(plan.recipe.id, plan.recipe.revision_id)];
    let recipe = parse_recipe(source, &RecipeLimits::default())
        .map_err(|err| fail("recipe", err.to_string()))?;
    let inputs: BTreeMap<String, f64> = recipe
        .inputs
        .iter()
        .filter_map(|code| body.value_mm(code).map(|v| (code.clone(), v)))
        .collect();
    let recipe_steps = evaluate(&recipe, &inputs).map_err(|err| fail("recipe", err.to_string()))?;
    let mut batches: Vec<(String, Vec<EvaluatedStep>)> = vec![(
        format!("recipe:{}@{}", plan.recipe.id, plan.recipe.revision_id),
        recipe_steps,
    )];
    let ordered = order_rules(
        c.rules,
        &plan
            .alterations
            .iter()
            .map(|a| a.rule.id)
            .collect::<Vec<_>>(),
        &entry.manifest.drafting_method.method_id,
    )
    .map_err(|err| fail("rules", err.to_string()))?;
    for r in ordered {
        let a = plan
            .alterations
            .iter()
            .find(|a| a.rule.id == r.rule_id)
            .expect("selected");
        let steps = evaluate_rule(c.rules, r, &a.parameters)
            .map_err(|err| fail("rule", err.to_string()))?;
        batches.push((format!("rule:{}@{}", r.rule_id, r.revision_id), steps));
    }

    let engine = Engine::new(c.tolerance.clone());
    let mut applied = Vec::new();
    for (source_ref, steps) in batches {
        let compiled = compile(&steps, &project, command_ids, actor)
            .map_err(|err| fail(&source_ref, err.to_string()))?;
        for s in compiled {
            let before_pom = measure_all(&project, c.poms, c.tolerance)
                .map_err(|err| fail(&s.step_id, err.to_string()))?;
            let result = engine
                .apply(&mut project, &s.command)
                .map_err(|err| fail(&s.step_id, err.to_string()))?;
            let after_pom = measure_all(&project, c.poms, c.tolerance)
                .map_err(|err| fail(&s.step_id, err.to_string()))?;
            applied.push(AppliedStep {
                step_id: s.step_id.clone(),
                source_ref: source_ref.clone(),
                status: StepStatus::Applied,
                affected_object_ids: result
                    .events
                    .iter()
                    .flat_map(|ev| ev.affected_ids.clone())
                    .collect(),
                before_pom,
                after_pom,
                warnings: result
                    .findings
                    .iter()
                    .map(|f| format!("{}: {}", f.rule_id, f.message))
                    .collect(),
            });
        }
    }

    let validation = validate_project(&project, c.tolerance);
    // Generation never approves: best possible outcome is review_required.
    let status = if validation.passes(ValidationLevel::Reviewable) {
        ReportStatus::ReviewRequired
    } else {
        ReportStatus::WorkingRevisionCreated
    };
    let mut warnings: Vec<String> = validation
        .findings
        .iter()
        .filter(|f| f.blocks.is_some())
        .map(|f| format!("{}: {}", f.rule_id, f.message))
        .collect();
    if project.is_synthetic() {
        warnings.push(
            "SYNTHETIC_NOT_FOR_PRODUCTION: output can never be approved for production".into(),
        );
    }
    let report = PatternGenerationReport {
        report_id: out.report_id,
        schema_version: REPORT_SCHEMA_VERSION.into(),
        tenant_id: plan.tenant_id,
        plan_id: plan.plan_id,
        engine_version: ENGINE_VERSION.into(),
        tolerance_profile_id: format!("{}@{}", c.tolerance.profile_id, c.tolerance.version),
        output_pattern_revision_id: out.revision_id,
        applied_steps: applied,
        validation_report_id: out.validation_report_id,
        warnings,
        status,
        created_at: created_at.into(),
        restriction_labels: project.provenance.restriction_labels.clone(),
    };
    let extras = PackageExtras {
        generation_plan: Some(serde_json::to_value(plan).expect("plan serialises")),
        generation_report: Some(serde_json::to_value(&report).expect("report serialises")),
        ..PackageExtras::default()
    };
    let pattx = package_bytes(
        &project,
        &extras,
        c.tolerance,
        &WriteOptions {
            created_at: created_at.into(),
        },
    )
    .map_err(|err| GenerationError::Package(err.to_string()))?;
    Ok(GenerationOutput {
        project,
        report,
        validation,
        pattx,
    })
}
