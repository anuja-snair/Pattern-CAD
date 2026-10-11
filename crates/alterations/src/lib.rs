//! # pattern_alterations — alteration rules and precedence (P1-027; M2-060)
//!
//! * `AlterationRuleManifest` mirrors the Phase 0 schema (+ ADR-0002 additive
//!   `restriction_labels`).
//! * A rule's geometry is an **operation template**: a recipe in the safe DSL
//!   whose `input`s are the rule's parameters. Applying a rule = evaluate the
//!   template with plan parameters → compile to `move_anchor` commands → enforce
//!   `maximum_adjustment_mm` (exceeding it escalates, never clamps).
//! * `order_rules` decides the execution order deterministically by
//!   (phase, priority, rule_id), verifies dependencies run first, and fails with
//!   an explainable error on conflicts, cycles, missing dependencies,
//!   incompatible methods or unusable status — the engine never "picks" a
//!   winner by accident (M2-060).

use pattern_domain::{ActorId, RestrictionLabel, RevisionId, RuleId};
use pattern_recipes::{evaluate, parse_recipe, EvaluatedStep, Recipe, RecipeLimits};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "alterations";

pub const ALTERATION_RULE_SCHEMA_VERSION: &str = "alteration-rule/0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleStatus {
    Draft,
    Candidate,
    Approved,
    Disabled,
    Superseded,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlterationRuleManifest {
    pub rule_id: RuleId,
    pub revision_id: RevisionId,
    pub schema_version: String,
    pub garment_family: String,
    pub compatible_method_ids: Vec<String>,
    pub trigger: serde_json::Map<String, serde_json::Value>,
    pub required_inputs: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preconditions: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contraindications: Vec<String>,
    pub operation_template_id: String,
    pub phase: u8,
    pub priority: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on_rule_ids: Vec<RuleId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts_with_rule_ids: Vec<RuleId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affected_piece_codes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affected_pom_codes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_adjustment_mm: Option<f64>,
    pub status: RuleStatus,
    pub approved_by: ActorId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_refs: Vec<String>,
    /// Additive field (ADR-0002).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub restriction_labels: Vec<RestrictionLabel>,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum RuleError {
    #[error("rule {rule}: {detail}")]
    Invalid { rule: String, detail: String },
    #[error("unknown rule {0}")]
    UnknownRule(String),
    #[error("rule {0} revision already registered with different content")]
    Immutable(String),
    #[error("rule {rule} is {status:?} and cannot be applied")]
    NotUsable { rule: String, status: RuleStatus },
    #[error("rule {rule} is not compatible with drafting method '{method}'")]
    IncompatibleMethod { rule: String, method: String },
    #[error("rule {rule} depends on rule {missing}, which is not selected")]
    MissingDependency { rule: String, missing: String },
    #[error("rules {a} and {b} conflict; choose one explicitly")]
    Conflict { a: String, b: String },
    #[error("rule {rule} depends on {dependency}, which is ordered after it (phase/priority)")]
    OrderViolation { rule: String, dependency: String },
    #[error("rule {0} is selected more than once")]
    Duplicate(String),
    #[error("rule {rule}: parameter '{parameter}' is missing or not a length")]
    Parameter { rule: String, parameter: String },
    #[error("rule {rule}: template evaluation failed: {detail}")]
    Template { rule: String, detail: String },
    #[error("rule {rule}: step {step} adjusts {amount_mm} mm, above the rule maximum {maximum_mm} mm — escalate to the Pattern SME")]
    AdjustmentExceeded {
        rule: String,
        step: String,
        amount_mm: f64,
        maximum_mm: f64,
    },
}

/// Registry of operation templates (DSL recipes) and rules.
#[derive(Debug, Clone, Default)]
pub struct RuleCatalogue {
    templates: BTreeMap<String, Recipe>,
    rules: BTreeMap<RuleId, AlterationRuleManifest>,
}

impl RuleCatalogue {
    pub fn add_template(&mut self, template_id: &str, source: &str) -> Result<(), RuleError> {
        let recipe =
            parse_recipe(source, &RecipeLimits::default()).map_err(|e| RuleError::Template {
                rule: template_id.into(),
                detail: e.to_string(),
            })?;
        self.templates.insert(template_id.into(), recipe);
        Ok(())
    }

    pub fn template(&self, id: &str) -> Option<&Recipe> {
        self.templates.get(id)
    }

    pub fn get(&self, id: RuleId) -> Option<&AlterationRuleManifest> {
        self.rules.get(&id)
    }

    /// Validate and register a rule (immutable per rule ID + revision).
    pub fn add_rule(&mut self, r: AlterationRuleManifest) -> Result<(), RuleError> {
        let bad = |d: &str| RuleError::Invalid {
            rule: r.rule_id.to_string(),
            detail: d.into(),
        };
        if r.schema_version != ALTERATION_RULE_SCHEMA_VERSION {
            return Err(bad("unsupported schema_version"));
        }
        if !(1..=9).contains(&r.phase) {
            return Err(bad("phase must be within 1..=9"));
        }
        if r.compatible_method_ids.is_empty() || r.required_inputs.is_empty() {
            return Err(bad(
                "compatible_method_ids and required_inputs must not be empty",
            ));
        }
        if let Some(m) = r.maximum_adjustment_mm {
            if !(m.is_finite() && m >= 0.0) {
                return Err(bad("maximum_adjustment_mm must be finite and >= 0"));
            }
        }
        let synthetic = r
            .restriction_labels
            .contains(&RestrictionLabel::SyntheticNotForProduction);
        if synthetic && r.status == RuleStatus::Approved {
            return Err(bad("a synthetic rule can never be approved"));
        }
        if r.depends_on_rule_ids.contains(&r.rule_id)
            || r.conflicts_with_rule_ids.contains(&r.rule_id)
        {
            return Err(bad("a rule cannot depend on or conflict with itself"));
        }
        let t = self
            .templates
            .get(&r.operation_template_id)
            .ok_or_else(|| bad("unknown operation_template_id"))?;
        let inputs: BTreeSet<&String> = t.inputs.iter().collect();
        let declared: BTreeSet<&String> = r.required_inputs.iter().collect();
        if inputs != declared {
            return Err(bad("required_inputs must equal the template inputs"));
        }
        let pieces: BTreeSet<&String> = t.steps.iter().map(|s| &s.piece_code).collect();
        if pieces.iter().any(|p| !r.affected_piece_codes.contains(p)) {
            return Err(bad(
                "affected_piece_codes must list every piece the template moves",
            ));
        }
        match self.rules.get(&r.rule_id) {
            Some(existing) if existing == &r => Ok(()),
            Some(_) => Err(RuleError::Immutable(r.rule_id.to_string())),
            None => {
                self.rules.insert(r.rule_id, r);
                Ok(())
            }
        }
    }
}

/// Validate a rule selection and return it in deterministic execution order.
pub fn order_rules<'a>(
    catalogue: &'a RuleCatalogue,
    selected: &[RuleId],
    method_id: &str,
) -> Result<Vec<&'a AlterationRuleManifest>, RuleError> {
    let mut set = BTreeSet::new();
    let mut rules = Vec::new();
    for id in selected {
        if !set.insert(*id) {
            return Err(RuleError::Duplicate(id.to_string()));
        }
        let r = catalogue
            .get(*id)
            .ok_or_else(|| RuleError::UnknownRule(id.to_string()))?;
        if !matches!(r.status, RuleStatus::Approved | RuleStatus::Candidate) {
            return Err(RuleError::NotUsable {
                rule: id.to_string(),
                status: r.status,
            });
        }
        if !r.compatible_method_ids.iter().any(|m| m == method_id) {
            return Err(RuleError::IncompatibleMethod {
                rule: id.to_string(),
                method: method_id.into(),
            });
        }
        rules.push(r);
    }
    for r in &rules {
        for d in &r.depends_on_rule_ids {
            if !set.contains(d) {
                return Err(RuleError::MissingDependency {
                    rule: r.rule_id.to_string(),
                    missing: d.to_string(),
                });
            }
        }
        for c in &r.conflicts_with_rule_ids {
            if set.contains(c) {
                let (a, b) = if r.rule_id < *c {
                    (r.rule_id, *c)
                } else {
                    (*c, r.rule_id)
                };
                return Err(RuleError::Conflict {
                    a: a.to_string(),
                    b: b.to_string(),
                });
            }
        }
    }
    rules.sort_by_key(|r| (r.phase, r.priority, r.rule_id));
    let position: BTreeMap<RuleId, usize> = rules
        .iter()
        .enumerate()
        .map(|(i, r)| (r.rule_id, i))
        .collect();
    for (i, r) in rules.iter().enumerate() {
        for d in &r.depends_on_rule_ids {
            if position[d] > i {
                return Err(RuleError::OrderViolation {
                    rule: r.rule_id.to_string(),
                    dependency: d.to_string(),
                });
            }
        }
    }
    Ok(rules)
}

/// Plan parameter value (schema: number, string or boolean).
pub type Parameters = BTreeMap<String, serde_json::Value>;

/// Evaluate a rule's template with plan parameters (lengths in mm) and enforce
/// the rule's maximum adjustment.
pub fn evaluate_rule(
    catalogue: &RuleCatalogue,
    rule: &AlterationRuleManifest,
    params: &Parameters,
) -> Result<Vec<EvaluatedStep>, RuleError> {
    let t = catalogue
        .template(&rule.operation_template_id)
        .ok_or_else(|| RuleError::Invalid {
            rule: rule.rule_id.to_string(),
            detail: "unknown operation_template_id".into(),
        })?;
    let mut inputs = BTreeMap::new();
    for p in &rule.required_inputs {
        let v = params
            .get(p)
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| RuleError::Parameter {
                rule: rule.rule_id.to_string(),
                parameter: p.clone(),
            })?;
        inputs.insert(p.clone(), v);
    }
    if let Some(extra) = params.keys().find(|k| !rule.required_inputs.contains(k)) {
        return Err(RuleError::Parameter {
            rule: rule.rule_id.to_string(),
            parameter: extra.clone(),
        });
    }
    let steps = evaluate(t, &inputs).map_err(|e| RuleError::Template {
        rule: rule.rule_id.to_string(),
        detail: e.to_string(),
    })?;
    if let Some(max) = rule.maximum_adjustment_mm {
        for s in &steps {
            let amount = (s.dx_mm * s.dx_mm + s.dy_mm * s.dy_mm).sqrt();
            if amount > max {
                return Err(RuleError::AdjustmentExceeded {
                    rule: rule.rule_id.to_string(),
                    step: s.step_id.clone(),
                    amount_mm: amount,
                    maximum_mm: max,
                });
            }
        }
    }
    Ok(steps)
}

pub mod synthetic;
