//! Measurement-definition registry (P1-021; M2-020).

use crate::authority::Authority;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum RegistryError {
    #[error("invalid measurement code '{0}' (^[a-z][a-z0-9_]{{1,63}}$)")]
    InvalidCode(String),
    #[error("duplicate measurement code '{0}'")]
    Duplicate(String),
    #[error("measurement '{code}': {detail}")]
    Invalid { code: String, detail: String },
    #[error("registry '{0}' must have a version >= 1")]
    Version(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeasurementKind {
    Linear,
    Circumference,
    Arc,
    Angle,
    Classification,
}

impl MeasurementKind {
    /// Kinds whose value is a length in millimetres.
    pub fn is_length(self) -> bool {
        matches!(self, Self::Linear | Self::Circumference | Self::Arc)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Requirement {
    Required,
    Optional,
    /// May be derived, but only by an approved, versioned derivation.
    Derived,
    NotDerivable,
}

/// Plausibility window for review. Values outside are flagged, never clamped.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlausibleRange {
    pub minimum_mm: f64,
    pub maximum_mm: f64,
}

/// Reference to an approved derivation (formula content is SME-owned).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DerivationRef {
    pub derivation_id: String,
    pub version: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyClass {
    /// Body measurement: never in general logs, events or telemetry.
    SensitiveBody,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasurementDefinition {
    pub code: String,
    pub label: String,
    pub kind: MeasurementKind,
    /// Anatomical landmarks / procedure text (SME-authored for real definitions).
    pub procedure: String,
    pub requirement: Requirement,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plausible_range: Option<PlausibleRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub derivation: Option<DerivationRef>,
    /// Allowed values for `classification` measurements.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classification_values: Vec<String>,
    /// Whether left/right values may be recorded separately.
    pub sided: bool,
    pub applies_to: Vec<String>,
    pub privacy: PrivacyClass,
    pub authority: Authority,
}

pub fn is_measurement_code(s: &str) -> bool {
    (2..=64).contains(&s.len())
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

impl MeasurementDefinition {
    pub fn validate(&self) -> Result<(), RegistryError> {
        let bad = |detail: &str| RegistryError::Invalid {
            code: self.code.clone(),
            detail: detail.into(),
        };
        if !is_measurement_code(&self.code) {
            return Err(RegistryError::InvalidCode(self.code.clone()));
        }
        if self.label.trim().is_empty() {
            return Err(bad("label is empty"));
        }
        if self.applies_to.is_empty() {
            return Err(bad("applies_to must name at least one garment family"));
        }
        match (self.kind, &self.plausible_range) {
            (MeasurementKind::Classification, Some(_)) => {
                return Err(bad("classification measurements have no mm range"))
            }
            (MeasurementKind::Classification, None) if self.classification_values.is_empty() => {
                return Err(bad("classification measurements need allowed values"))
            }
            (k, _)
                if k != MeasurementKind::Classification
                    && !self.classification_values.is_empty() =>
            {
                return Err(bad("only classification measurements have allowed values"))
            }
            (_, Some(r))
                if !(r.minimum_mm.is_finite()
                    && r.maximum_mm.is_finite()
                    && 0.0 < r.minimum_mm
                    && r.minimum_mm < r.maximum_mm) =>
            {
                return Err(bad("plausible range must satisfy 0 < minimum < maximum"));
            }
            _ => {}
        }
        if (self.requirement == Requirement::Derived) != self.derivation.is_some() {
            return Err(bad(
                "exactly the 'derived' requirement carries a derivation reference",
            ));
        }
        Ok(())
    }
}

/// Immutable, versioned set of definitions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasurementRegistry {
    pub registry_id: String,
    pub version: u32,
    pub authority: Authority,
    definitions: BTreeMap<String, MeasurementDefinition>,
}

impl MeasurementRegistry {
    pub fn new(
        registry_id: &str,
        version: u32,
        authority: Authority,
        defs: Vec<MeasurementDefinition>,
    ) -> Result<Self, RegistryError> {
        if version == 0 {
            return Err(RegistryError::Version(registry_id.into()));
        }
        let mut definitions = BTreeMap::new();
        for d in defs {
            d.validate()?;
            // A registry is only as authoritative as its weakest definition.
            if d.authority < authority {
                return Err(RegistryError::Invalid {
                    code: d.code.clone(),
                    detail: "definition authority is below the registry authority".into(),
                });
            }
            if definitions.insert(d.code.clone(), d.clone()).is_some() {
                return Err(RegistryError::Duplicate(d.code));
            }
        }
        Ok(Self {
            registry_id: registry_id.into(),
            version,
            authority,
            definitions,
        })
    }

    pub fn get(&self, code: &str) -> Option<&MeasurementDefinition> {
        self.definitions.get(code)
    }

    pub fn definitions(&self) -> impl Iterator<Item = &MeasurementDefinition> {
        self.definitions.values()
    }

    pub fn required_for(&self, garment_family: &str) -> Vec<&MeasurementDefinition> {
        self.definitions
            .values()
            .filter(|d| {
                d.requirement == Requirement::Required
                    && d.applies_to.iter().any(|g| g == garment_family)
            })
            .collect()
    }

    /// Phase 1 synthetic registry. Codes are deliberately *not* real body
    /// landmarks, so nothing can mistake them for a tailoring ontology.
    pub fn synthetic_phase1() -> Self {
        let d = |code: &str, kind, req, range: Option<(f64, f64)>, sided| MeasurementDefinition {
            code: code.into(),
            label: format!("Synthetic {}", code.replace('_', " ")),
            kind,
            procedure:
                "SYNTHETIC_NOT_FOR_PRODUCTION: pipeline test input with no anatomical meaning."
                    .into(),
            requirement: req,
            plausible_range: range.map(|(minimum_mm, maximum_mm)| PlausibleRange {
                minimum_mm,
                maximum_mm,
            }),
            derivation: None,
            classification_values: vec![],
            sided,
            applies_to: vec!["trouser".into()],
            privacy: PrivacyClass::SensitiveBody,
            authority: Authority::Synthetic,
        };
        let mut class = d(
            "synthetic_class_c",
            MeasurementKind::Classification,
            Requirement::Optional,
            None,
            false,
        );
        class.classification_values = vec!["variant_one".into(), "variant_two".into()];
        Self::new(
            "synthetic_phase1",
            1,
            Authority::Synthetic,
            vec![
                d(
                    "synthetic_girth_a",
                    MeasurementKind::Circumference,
                    Requirement::Required,
                    Some((400.0, 2000.0)),
                    false,
                ),
                d(
                    "synthetic_girth_b",
                    MeasurementKind::Circumference,
                    Requirement::Required,
                    Some((400.0, 2000.0)),
                    false,
                ),
                d(
                    "synthetic_length_a",
                    MeasurementKind::Linear,
                    Requirement::Required,
                    Some((300.0, 1500.0)),
                    true,
                ),
                d(
                    "synthetic_length_b",
                    MeasurementKind::Linear,
                    Requirement::Optional,
                    Some((50.0, 600.0)),
                    false,
                ),
                class,
            ],
        )
        .expect("static synthetic registry is valid")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> MeasurementDefinition {
        MeasurementRegistry::synthetic_phase1()
            .get("synthetic_girth_a")
            .unwrap()
            .clone()
    }

    #[test]
    fn synthetic_registry_is_valid_and_synthetic() {
        let r = MeasurementRegistry::synthetic_phase1();
        assert_eq!(r.authority, Authority::Synthetic);
        assert!(r
            .definitions()
            .all(|d| d.authority == Authority::Synthetic && d.procedure.contains("SYNTHETIC")));
        assert_eq!(r.required_for("trouser").len(), 3);
        assert!(r.required_for("jacket").is_empty());
        assert!(!r.authority.is_production_usable());
    }

    #[test]
    fn rejects_bad_codes_ranges_and_duplicates() {
        let mut d = base();
        d.code = "Waist".into();
        assert!(matches!(d.validate(), Err(RegistryError::InvalidCode(_))));
        let mut d = base();
        d.plausible_range = Some(PlausibleRange {
            minimum_mm: 900.0,
            maximum_mm: 100.0,
        });
        assert!(d.validate().is_err());
        let mut d = base();
        d.plausible_range = Some(PlausibleRange {
            minimum_mm: 0.0,
            maximum_mm: 100.0,
        });
        assert!(d.validate().is_err());
        assert!(matches!(
            MeasurementRegistry::new("x", 1, Authority::Synthetic, vec![base(), base()]),
            Err(RegistryError::Duplicate(_))
        ));
        assert!(matches!(
            MeasurementRegistry::new("x", 0, Authority::Synthetic, vec![]),
            Err(RegistryError::Version(_))
        ));
    }

    #[test]
    fn classification_and_derivation_rules() {
        let mut d = base();
        d.kind = MeasurementKind::Classification;
        assert!(
            d.validate().is_err(),
            "classification cannot carry a mm range"
        );
        let mut d = base();
        d.requirement = Requirement::Derived;
        assert!(
            d.validate().is_err(),
            "derived needs a derivation reference"
        );
        d.derivation = Some(DerivationRef {
            derivation_id: "sme_derivation".into(),
            version: 1,
        });
        d.validate().unwrap();
    }

    #[test]
    fn synthetic_definitions_cannot_enter_an_sme_registry() {
        let err =
            MeasurementRegistry::new("prod", 1, Authority::SmeApproved, vec![base()]).unwrap_err();
        assert!(err.to_string().contains("authority"));
    }

    #[test]
    fn round_trips_as_json() {
        let r = MeasurementRegistry::synthetic_phase1();
        let back: MeasurementRegistry =
            serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(back, r);
    }
}
