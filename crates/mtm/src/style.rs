//! StyleSpec v0.1 for trousers (P1-023).
//!
//! The attribute vocabulary is data (`StyleRegistry`). The Phase 1 trouser
//! vocabulary is a *candidate* list of customer-facing options awaiting
//! Pattern SME confirmation (SME-0003); choosing an option never implies a
//! geometric change unless an approved recipe/rule consumes it.

use crate::authority::Authority;
use pattern_domain::{RevisionId, StyleSpecId, TenantId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const STYLE_SPEC_SCHEMA_VERSION: &str = "style-spec/0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GarmentFamily {
    Trouser,
    Shirt,
    Waistcoat,
    Jacket,
    Other,
}

impl GarmentFamily {
    pub fn code(self) -> &'static str {
        match self {
            Self::Trouser => "trouser",
            Self::Shirt => "shirt",
            Self::Waistcoat => "waistcoat",
            Self::Jacket => "jacket",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StyleStatus {
    Draft,
    NeedsConfirmation,
    Confirmed,
    Superseded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StyleSourceKind {
    Manual,
    TextInference,
    ImageInference,
    Template,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StyleValue {
    Flag(bool),
    Number(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleAttribute {
    pub code: String,
    pub value: StyleValue,
    pub source_kind: StyleSourceKind,
    pub confidence: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_ref: Option<String>,
    pub confirmed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleSpec {
    pub style_spec_id: StyleSpecId,
    pub schema_version: String,
    pub revision_id: RevisionId,
    pub tenant_id: TenantId,
    pub garment_family: GarmentFamily,
    pub status: StyleStatus,
    pub attributes: Vec<StyleAttribute>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reference_asset_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl StyleSpec {
    pub fn text(&self, code: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|a| a.code == code)
            .and_then(|a| match &a.value {
                StyleValue::Text(t) => Some(t.as_str()),
                _ => None,
            })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum StyleValueType {
    Choice { values: Vec<String> },
    Flag,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleAttributeDefinition {
    pub code: String,
    pub label: String,
    pub value_type: StyleValueType,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleRegistry {
    pub registry_id: String,
    pub version: u32,
    pub garment_family: GarmentFamily,
    pub authority: Authority,
    pub definitions: Vec<StyleAttributeDefinition>,
}

impl StyleRegistry {
    pub fn get(&self, code: &str) -> Option<&StyleAttributeDefinition> {
        self.definitions.iter().find(|d| d.code == code)
    }

    /// Phase 1 trouser option vocabulary — candidate, pending SME-0003.
    pub fn trouser_phase1() -> Self {
        let choice =
            |code: &str, label: &str, values: &[&str], required: bool| StyleAttributeDefinition {
                code: code.into(),
                label: label.into(),
                value_type: StyleValueType::Choice {
                    values: values.iter().map(|v| (*v).to_owned()).collect(),
                },
                required,
            };
        Self {
            registry_id: "trouser_style_phase1".into(),
            version: 1,
            garment_family: GarmentFamily::Trouser,
            authority: Authority::Candidate,
            definitions: vec![
                choice(
                    "front_style",
                    "Front style",
                    &["flat_front", "single_pleat", "double_pleat"],
                    true,
                ),
                choice(
                    "fit_category",
                    "Fit category",
                    &["slim", "regular", "relaxed"],
                    true,
                ),
                choice("closure", "Closure", &["zip_fly", "button_fly"], false),
                choice(
                    "waistband",
                    "Waistband",
                    &["standard", "extended_tab", "side_adjusters"],
                    false,
                ),
                choice("hem_finish", "Hem finish", &["plain", "turn_up"], false),
                choice(
                    "back_pockets",
                    "Back pockets",
                    &["none", "one", "two"],
                    false,
                ),
                StyleAttributeDefinition {
                    code: "belt_loops".into(),
                    label: "Belt loops".into(),
                    value_type: StyleValueType::Flag,
                    required: false,
                },
            ],
        }
    }
}

/// Screen state of an attribute (Phase 1 screen spec: Confirmed / Inferred / Required).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttributeState {
    Confirmed,
    Inferred,
    Required,
    Unset,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StyleIssue {
    pub rule_id: &'static str,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StyleValidationReport {
    pub errors: Vec<StyleIssue>,
    pub clarifications: Vec<StyleIssue>,
    pub states: BTreeMap<String, AttributeState>,
    pub vocabulary_authority: Authority,
    pub ready_for_generation: bool,
}

fn si(rule_id: &'static str, code: &str, message: &str) -> StyleIssue {
    StyleIssue {
        rule_id,
        code: code.into(),
        message: message.into(),
    }
}

pub fn validate_style_spec(s: &StyleSpec, reg: &StyleRegistry) -> StyleValidationReport {
    let (mut errors, mut clar) = (Vec::new(), Vec::new());
    let mut states = BTreeMap::new();
    if s.schema_version != STYLE_SPEC_SCHEMA_VERSION {
        errors.push(si(
            "M2.STYLE.SCHEMA_VERSION",
            "",
            "unsupported schema_version",
        ));
    }
    if s.garment_family != reg.garment_family {
        errors.push(si(
            "M2.STYLE.GARMENT",
            s.garment_family.code(),
            "style registry is for a different garment family",
        ));
    }
    if s.notes.as_ref().is_some_and(|n| n.chars().count() > 4000) {
        errors.push(si("M2.STYLE.NOTES", "", "notes exceed 4000 characters"));
    }
    let mut seen = BTreeSet::new();
    for a in &s.attributes {
        if !seen.insert(a.code.as_str()) {
            errors.push(si(
                "M2.STYLE.DUPLICATE",
                &a.code,
                "attribute given more than once",
            ));
            continue;
        }
        if !(a.confidence.is_finite() && (0.0..=1.0).contains(&a.confidence)) {
            errors.push(si(
                "M2.STYLE.CONFIDENCE",
                &a.code,
                "confidence must be within [0, 1]",
            ));
        }
        let Some(def) = reg.get(&a.code) else {
            errors.push(si(
                "M2.STYLE.UNKNOWN",
                &a.code,
                "attribute is not in the style vocabulary",
            ));
            continue;
        };
        let ok = match (&def.value_type, &a.value) {
            (StyleValueType::Choice { values }, StyleValue::Text(t)) => values.contains(t),
            (StyleValueType::Flag, StyleValue::Flag(_)) => true,
            _ => false,
        };
        if !ok {
            errors.push(si(
                "M2.STYLE.VALUE",
                &a.code,
                "value is not allowed for this attribute",
            ));
        }
        let inferred = matches!(
            a.source_kind,
            StyleSourceKind::TextInference | StyleSourceKind::ImageInference
        );
        if inferred && !a.confirmed {
            clar.push(si(
                "M2.STYLE.UNCONFIRMED",
                &a.code,
                "inferred attribute must be confirmed",
            ));
            states.insert(a.code.clone(), AttributeState::Inferred);
        } else {
            states.insert(a.code.clone(), AttributeState::Confirmed);
        }
    }
    for d in &reg.definitions {
        if !states.contains_key(&d.code) {
            if d.required {
                clar.push(si(
                    "M2.STYLE.MISSING_REQUIRED",
                    &d.code,
                    "required attribute is missing",
                ));
                states.insert(d.code.clone(), AttributeState::Required);
            } else {
                states.insert(d.code.clone(), AttributeState::Unset);
            }
        }
    }
    if s.status != StyleStatus::Confirmed {
        clar.push(si(
            "M2.STYLE.NOT_CONFIRMED",
            "",
            "style must be confirmed before generation",
        ));
    }
    errors.sort();
    clar.sort();
    let ready = errors.is_empty() && clar.is_empty();
    StyleValidationReport {
        errors,
        clarifications: clar,
        states,
        vocabulary_authority: reg.authority,
        ready_for_generation: ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthetic;

    fn run(s: &StyleSpec) -> StyleValidationReport {
        validate_style_spec(s, &StyleRegistry::trouser_phase1())
    }

    fn rules(v: &[StyleIssue]) -> Vec<&'static str> {
        v.iter().map(|i| i.rule_id).collect()
    }

    #[test]
    fn confirmed_spec_is_ready() {
        let r = run(&synthetic::style_spec());
        assert!(r.ready_for_generation, "{r:?}");
        assert_eq!(r.states["front_style"], AttributeState::Confirmed);
        assert_eq!(r.states["waistband"], AttributeState::Unset);
        assert_eq!(r.vocabulary_authority, Authority::Candidate);
    }

    #[test]
    fn inferred_unconfirmed_and_missing_required() {
        let mut s = synthetic::style_spec();
        s.attributes[0].source_kind = StyleSourceKind::TextInference;
        s.attributes[0].confirmed = false;
        s.attributes.retain(|a| a.code != "fit_category");
        let r = run(&s);
        assert_eq!(r.states["front_style"], AttributeState::Inferred);
        assert_eq!(r.states["fit_category"], AttributeState::Required);
        assert_eq!(
            rules(&r.clarifications),
            vec!["M2.STYLE.MISSING_REQUIRED", "M2.STYLE.UNCONFIRMED"]
        );
    }

    #[test]
    fn unknown_bad_value_duplicate_and_wrong_garment() {
        let mut s = synthetic::style_spec();
        s.attributes.push(StyleAttribute {
            code: "lapel_width".into(),
            value: StyleValue::Number(80.0),
            source_kind: StyleSourceKind::Manual,
            confidence: 1.0,
            evidence_ref: None,
            confirmed: true,
        });
        s.attributes[1].value = StyleValue::Text("skinny".into());
        let dup = s.attributes[0].clone();
        s.attributes.push(dup);
        s.garment_family = GarmentFamily::Jacket;
        let e = rules(&run(&s).errors);
        for want in [
            "M2.STYLE.UNKNOWN",
            "M2.STYLE.VALUE",
            "M2.STYLE.DUPLICATE",
            "M2.STYLE.GARMENT",
        ] {
            assert!(e.contains(&want), "{want} in {e:?}");
        }
    }

    #[test]
    fn flag_type_enforced() {
        let mut s = synthetic::style_spec();
        s.attributes.push(StyleAttribute {
            code: "belt_loops".into(),
            value: StyleValue::Text("yes".into()),
            source_kind: StyleSourceKind::Manual,
            confidence: 1.0,
            evidence_ref: None,
            confirmed: true,
        });
        assert!(rules(&run(&s).errors).contains(&"M2.STYLE.VALUE"));
    }
}
