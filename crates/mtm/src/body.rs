//! BodyProfile v0.1 and its validation (P1-022; M2-030).
//!
//! Validation returns errors, warnings and clarifications. It never fills a
//! missing value, never clamps, never converts silently, and never echoes a
//! measurement value in a message (body data is sensitive, MOI §4.7).

use crate::authority::Authority;
use crate::measurement::{MeasurementKind, MeasurementRegistry};
use pattern_domain::{ActorId, BodyProfileId, RevisionId, TenantId, ToleranceProfile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const BODY_PROFILE_SCHEMA_VERSION: &str = "body-profile/0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileStatus {
    Draft,
    NeedsConfirmation,
    Confirmed,
    Superseded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    None,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Manual,
    CustomerText,
    OperatorDictation,
    ImageEstimate,
    Scan,
    ApprovedDerivation,
}

impl SourceKind {
    /// Sources that must be confirmed by a person before production generation.
    pub fn needs_confirmation(self) -> bool {
        matches!(
            self,
            Self::CustomerText | Self::OperatorDictation | Self::ImageEstimate
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub kind: SourceKind,
    pub confidence: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmed_by: Option<ActorId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OriginalUnit {
    #[serde(rename = "mm")]
    Mm,
    #[serde(rename = "cm")]
    Cm,
    #[serde(rename = "in")]
    In,
    #[serde(rename = "text")]
    Text,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OriginalValue {
    Number(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measurement {
    pub code: String,
    /// Canonical value. "Not measured" is represented by absence, never by 0.
    pub value_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_value: Option<OriginalValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_unit: Option<OriginalUnit>,
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub code: String,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyProfile {
    pub profile_id: BodyProfileId,
    pub schema_version: String,
    pub revision_id: RevisionId,
    pub tenant_id: TenantId,
    pub status: ProfileStatus,
    pub measurements: Vec<Measurement>,
    pub observations: Vec<Observation>,
    #[serde(default)]
    pub asymmetry_present: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at: Option<String>,
}

impl BodyProfile {
    /// Value of a measurement (unsided or `none` side).
    pub fn value_mm(&self, code: &str) -> Option<f64> {
        self.measurements
            .iter()
            .find(|m| m.code == code && matches!(m.side, None | Some(Side::None)))
            .map(|m| m.value_mm)
    }
}

/// What the profile will be used for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GarmentContext {
    pub garment_family: String,
    /// Extra codes required by the selected block (in addition to the registry).
    pub block_required: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Issue {
    pub rule_id: &'static str,
    /// Measurement/observation code (never the value).
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MeasurementValidationReport {
    pub errors: Vec<Issue>,
    pub warnings: Vec<Issue>,
    /// Questions that must be answered before generation (M2-030).
    pub clarifications: Vec<Issue>,
    pub registry_authority: Authority,
    pub ready_for_generation: bool,
}

fn issue(rule_id: &'static str, code: &str, message: impl Into<String>) -> Issue {
    Issue {
        rule_id,
        code: code.into(),
        message: message.into(),
    }
}

/// Validate a body profile against a registry for a garment context.
pub fn validate_body_profile(
    p: &BodyProfile,
    registry: &MeasurementRegistry,
    ctx: &GarmentContext,
    tol: &ToleranceProfile,
) -> MeasurementValidationReport {
    let (mut errors, mut warnings, mut clar) = (Vec::new(), Vec::new(), Vec::new());
    if p.schema_version != BODY_PROFILE_SCHEMA_VERSION {
        errors.push(issue(
            "M2.BODY.SCHEMA_VERSION",
            "",
            "unsupported schema_version",
        ));
    }
    let mut seen: BTreeMap<(String, Side), f64> = BTreeMap::new();
    for m in &p.measurements {
        let side = m.side.unwrap_or(Side::None);
        let check_source =
            |s: &Source, code: &str, errors: &mut Vec<Issue>, clar: &mut Vec<Issue>| {
                if !(s.confidence.is_finite() && (0.0..=1.0).contains(&s.confidence)) {
                    errors.push(issue(
                        "M2.BODY.CONFIDENCE",
                        code,
                        "confidence must be within [0, 1]",
                    ));
                }
                if s.kind.needs_confirmation() && s.confirmed_by.is_none() {
                    clar.push(issue(
                        "M2.BODY.UNCONFIRMED",
                        code,
                        "estimated value must be confirmed by a person",
                    ));
                }
            };
        check_source(&m.source, &m.code, &mut errors, &mut clar);
        let Some(def) = registry.get(&m.code) else {
            errors.push(issue(
                "M2.BODY.UNKNOWN_CODE",
                &m.code,
                "measurement code is not in the registry",
            ));
            continue;
        };
        if !def.kind.is_length() && def.kind != MeasurementKind::Angle {
            errors.push(issue(
                "M2.BODY.KIND",
                &m.code,
                "classification values belong in observations",
            ));
            continue;
        }
        if !(m.value_mm.is_finite() && m.value_mm > 0.0) {
            errors.push(issue(
                "M2.BODY.NON_POSITIVE",
                &m.code,
                "value must be > 0; omit unmeasured values",
            ));
            continue;
        }
        if side != Side::None && !def.sided {
            errors.push(issue(
                "M2.BODY.SIDE",
                &m.code,
                "this measurement is not recorded per side",
            ));
        }
        if seen.insert((m.code.clone(), side), m.value_mm).is_some() {
            errors.push(issue(
                "M2.BODY.DUPLICATE",
                &m.code,
                "measurement recorded more than once for the same side",
            ));
        }
        if let Some(r) = def.plausible_range {
            if m.value_mm < r.minimum_mm || m.value_mm > r.maximum_mm {
                let unit_slip = [10.0, 0.1, 25.4, 1.0 / 25.4]
                    .iter()
                    .any(|k| (r.minimum_mm..=r.maximum_mm).contains(&(m.value_mm * k)));
                warnings.push(issue(
                    "M2.BODY.IMPLAUSIBLE",
                    &m.code,
                    if unit_slip {
                        "outside plausible range; looks like a unit mistake"
                    } else {
                        "outside plausible range; confirm the value"
                    },
                ));
                clar.push(issue(
                    "M2.BODY.CONFIRM_IMPLAUSIBLE",
                    &m.code,
                    "confirm or correct the implausible value",
                ));
            }
        }
        match (&m.original_value, m.original_unit) {
            (Some(OriginalValue::Number(v)), Some(u)) if u != OriginalUnit::Text => {
                let factor = match u {
                    OriginalUnit::Mm => 1.0,
                    OriginalUnit::Cm => 10.0,
                    OriginalUnit::In => 25.4,
                    OriginalUnit::Text => unreachable!(),
                };
                if !(v * factor - m.value_mm)
                    .abs()
                    .le(&tol.point_coincidence_mm)
                {
                    errors.push(issue(
                        "M2.BODY.NORMALISATION",
                        &m.code,
                        "value_mm does not match the original value and unit",
                    ));
                }
            }
            (Some(OriginalValue::Number(_)), Some(OriginalUnit::Text))
            | (
                Some(OriginalValue::Text(_)),
                Some(OriginalUnit::Mm | OriginalUnit::Cm | OriginalUnit::In),
            ) => {
                errors.push(issue(
                    "M2.BODY.ORIGINAL",
                    &m.code,
                    "original value and unit disagree",
                ));
            }
            (Some(_), None) => errors.push(issue(
                "M2.BODY.ORIGINAL",
                &m.code,
                "original value needs its unit",
            )),
            _ => {}
        }
        if m.source.kind == crate::body::SourceKind::ApprovedDerivation && def.derivation.is_none()
        {
            errors.push(issue(
                "M2.BODY.DERIVATION",
                &m.code,
                "no approved derivation exists for this measurement",
            ));
        }
    }
    // Left/right differences must be declared.
    for ((code, side), v) in &seen {
        if *side == Side::Left {
            if let Some(r) = seen.get(&(code.clone(), Side::Right)) {
                if !tol.lengths_equal(*v, *r) && !p.asymmetry_present {
                    warnings.push(issue(
                        "M2.BODY.ASYMMETRY_UNDECLARED",
                        code,
                        "left and right differ but asymmetry_present is false",
                    ));
                }
            }
        }
    }
    for o in &p.observations {
        if !(o.source.confidence.is_finite() && (0.0..=1.0).contains(&o.source.confidence)) {
            errors.push(issue(
                "M2.BODY.CONFIDENCE",
                &o.code,
                "confidence must be within [0, 1]",
            ));
        }
        if o.source.kind.needs_confirmation() && o.source.confirmed_by.is_none() {
            clar.push(issue(
                "M2.BODY.UNCONFIRMED",
                &o.code,
                "estimated observation must be confirmed by a person",
            ));
        }
        match registry.get(&o.code) {
            Some(def) if def.kind == MeasurementKind::Classification => {
                if !def.classification_values.contains(&o.value) {
                    errors.push(issue(
                        "M2.BODY.CLASS_VALUE",
                        &o.code,
                        "value is not an allowed classification",
                    ));
                }
            }
            Some(_) => errors.push(issue(
                "M2.BODY.KIND",
                &o.code,
                "numeric measurements belong in measurements",
            )),
            None => errors.push(issue(
                "M2.BODY.UNKNOWN_CODE",
                &o.code,
                "observation code is not in the registry",
            )),
        }
    }
    // Missing required values become clarifications, never defaults.
    let mut required: Vec<String> = registry
        .required_for(&ctx.garment_family)
        .iter()
        .map(|d| d.code.clone())
        .collect();
    required.extend(ctx.block_required.iter().cloned());
    required.sort();
    required.dedup();
    for code in required {
        if registry.get(&code).is_none() {
            errors.push(issue(
                "M2.BODY.CONTEXT_UNKNOWN",
                &code,
                "block requires a code missing from the registry",
            ));
        } else if !seen.keys().any(|(c, _)| *c == code) {
            clar.push(issue(
                "M2.BODY.MISSING_REQUIRED",
                &code,
                "required measurement is missing",
            ));
        }
    }
    if p.status != ProfileStatus::Confirmed {
        clar.push(issue(
            "M2.BODY.NOT_CONFIRMED",
            "",
            "profile must be confirmed before generation",
        ));
    }
    for v in [&mut errors, &mut warnings, &mut clar] {
        v.sort();
        v.dedup();
    }
    let ready = errors.is_empty() && clar.is_empty();
    MeasurementValidationReport {
        errors,
        warnings,
        clarifications: clar,
        registry_authority: registry.authority,
        ready_for_generation: ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pattern_domain::DeterministicIdSource;

    fn tol() -> ToleranceProfile {
        ToleranceProfile::synthetic_dev()
    }

    fn ctx() -> GarmentContext {
        GarmentContext {
            garment_family: "trouser".into(),
            block_required: vec![],
        }
    }

    fn m(code: &str, v: f64) -> Measurement {
        Measurement {
            code: code.into(),
            value_mm: v,
            side: None,
            original_value: Some(OriginalValue::Number(v / 10.0)),
            original_unit: Some(OriginalUnit::Cm),
            source: Source {
                kind: SourceKind::Manual,
                confidence: 1.0,
                evidence_ref: None,
                confirmed_by: None,
            },
        }
    }

    pub(crate) fn profile() -> BodyProfile {
        let mut ids = DeterministicIdSource::new("body");
        BodyProfile {
            profile_id: BodyProfileId::generate(&mut ids),
            schema_version: BODY_PROFILE_SCHEMA_VERSION.into(),
            revision_id: RevisionId::generate(&mut ids),
            tenant_id: TenantId::generate(&mut ids),
            status: ProfileStatus::Confirmed,
            measurements: vec![
                m("synthetic_girth_a", 820.0),
                m("synthetic_girth_b", 960.0),
                m("synthetic_length_a", 1040.0),
            ],
            observations: vec![],
            asymmetry_present: false,
            captured_at: None,
        }
    }

    fn run(p: &BodyProfile) -> MeasurementValidationReport {
        validate_body_profile(p, &MeasurementRegistry::synthetic_phase1(), &ctx(), &tol())
    }

    fn rules(v: &[Issue]) -> Vec<&'static str> {
        v.iter().map(|i| i.rule_id).collect()
    }

    #[test]
    fn complete_confirmed_profile_is_ready() {
        let r = run(&profile());
        assert!(r.ready_for_generation, "{r:?}");
        assert_eq!(r.registry_authority, Authority::Synthetic);
    }

    #[test]
    fn missing_required_is_a_clarification_never_a_default() {
        let mut p = profile();
        p.measurements.retain(|x| x.code != "synthetic_length_a");
        let r = run(&p);
        assert!(!r.ready_for_generation);
        assert_eq!(rules(&r.clarifications), vec!["M2.BODY.MISSING_REQUIRED"]);
        assert!(p.value_mm("synthetic_length_a").is_none());
    }

    #[test]
    fn zero_unknown_duplicate_and_side_errors() {
        let mut p = profile();
        p.measurements[0].value_mm = 0.0;
        p.measurements.push(m("synthetic_girth_b", 960.0));
        p.measurements.push(m("waist", 800.0));
        let mut sided = m("synthetic_girth_b", 961.0);
        sided.side = Some(Side::Left);
        p.measurements.push(sided);
        let r = run(&p);
        let e = rules(&r.errors);
        for want in [
            "M2.BODY.NON_POSITIVE",
            "M2.BODY.DUPLICATE",
            "M2.BODY.UNKNOWN_CODE",
            "M2.BODY.SIDE",
        ] {
            assert!(e.contains(&want), "{want} missing in {e:?}");
        }
    }

    #[test]
    fn unit_mistake_is_flagged_without_echoing_value() {
        let mut p = profile();
        p.measurements[0] = m("synthetic_girth_a", 82.0); // entered as cm into mm
        let r = run(&p);
        assert!(r.warnings[0].message.contains("unit mistake"));
        assert!(!serde_json::to_string(&r).unwrap().contains("82"));
        assert!(rules(&r.clarifications).contains(&"M2.BODY.CONFIRM_IMPLAUSIBLE"));
    }

    #[test]
    fn normalisation_must_match_original() {
        let mut p = profile();
        p.measurements[0].original_value = Some(OriginalValue::Number(80.0));
        assert!(rules(&run(&p).errors).contains(&"M2.BODY.NORMALISATION"));
        let mut p = profile();
        p.measurements[0].original_unit = Some(OriginalUnit::Text);
        assert!(rules(&run(&p).errors).contains(&"M2.BODY.ORIGINAL"));
    }

    #[test]
    fn estimates_need_human_confirmation() {
        let mut p = profile();
        p.measurements[0].source.kind = SourceKind::ImageEstimate;
        p.measurements[0].source.confidence = 0.6;
        let r = run(&p);
        assert_eq!(rules(&r.clarifications), vec!["M2.BODY.UNCONFIRMED"]);
        p.measurements[0].source.confirmed_by =
            Some(ActorId::generate(&mut DeterministicIdSource::new("op")));
        assert!(run(&p).ready_for_generation);
    }

    #[test]
    fn asymmetry_must_be_declared() {
        let mut p = profile();
        p.measurements.retain(|x| x.code != "synthetic_length_a");
        let mut l = m("synthetic_length_a", 1040.0);
        l.side = Some(Side::Left);
        let mut r = m("synthetic_length_a", 1050.0);
        r.side = Some(Side::Right);
        p.measurements.extend([l, r]);
        assert!(rules(&run(&p).warnings).contains(&"M2.BODY.ASYMMETRY_UNDECLARED"));
        p.asymmetry_present = true;
        assert!(run(&p).warnings.is_empty());
    }

    #[test]
    fn observations_and_status() {
        let mut p = profile();
        p.observations.push(Observation {
            code: "synthetic_class_c".into(),
            value: "variant_three".into(),
            side: None,
            source: Source {
                kind: SourceKind::Manual,
                confidence: 1.0,
                evidence_ref: None,
                confirmed_by: None,
            },
        });
        p.status = ProfileStatus::Draft;
        let r = run(&p);
        assert!(rules(&r.errors).contains(&"M2.BODY.CLASS_VALUE"));
        assert!(rules(&r.clarifications).contains(&"M2.BODY.NOT_CONFIRMED"));
    }

    #[test]
    fn block_requirements_extend_the_registry() {
        let p = profile();
        let c = GarmentContext {
            garment_family: "trouser".into(),
            block_required: vec!["synthetic_length_b".into(), "nonexistent_code".into()],
        };
        let r = validate_body_profile(&p, &MeasurementRegistry::synthetic_phase1(), &c, &tol());
        assert!(rules(&r.clarifications).contains(&"M2.BODY.MISSING_REQUIRED"));
        assert!(rules(&r.errors).contains(&"M2.BODY.CONTEXT_UNKNOWN"));
    }
}
