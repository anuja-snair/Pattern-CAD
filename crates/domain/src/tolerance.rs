//! Named tolerance profiles (FND-040: "Every tolerance is explicit or referenced
//! from a named ToleranceProfile"; MOI §4.2).
//!
//! Geometric comparisons in every crate take a `&ToleranceProfile`; unlabelled
//! epsilon literals are forbidden outside this module.
//!
//! Authority note: the only built-in profile, `SYNTHETIC_DEV` v1, contains
//! *numerical-robustness* values for synthetic fixtures (floating-point
//! coincidence, closure and degeneracy checks). They are NOT garment
//! construction tolerances. Production construction/POM tolerances are
//! `SME_REQUIRED` (see docs/governance/SME_REQUIRED_REGISTER.md, SME-0001) and
//! must arrive as a separately approved, versioned profile.

use crate::units::Point2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ToleranceError {
    #[error("tolerance profile id '{0}' must match ^[A-Z][A-Z0-9_]{{1,63}}$")]
    InvalidId(String),
    #[error("tolerance field '{field}' must be finite and > 0, got {value}")]
    NonPositive { field: &'static str, value: f64 },
    #[error("tolerance profile is inconsistent: {0}")]
    Inconsistent(&'static str),
    #[error("unknown tolerance profile {0} v{1}")]
    Unknown(String, u32),
    #[error("tolerance profile {0} v{1} is already registered")]
    Duplicate(String, u32),
}

/// Stable profile name, e.g. `SYNTHETIC_DEV`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ToleranceProfileId(String);

impl ToleranceProfileId {
    pub fn new(value: &str) -> Result<Self, ToleranceError> {
        let ok = (2..=64).contains(&value.len())
            && value.as_bytes()[0].is_ascii_uppercase()
            && value
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        if ok {
            Ok(Self(value.to_owned()))
        } else {
            Err(ToleranceError::InvalidId(value.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ToleranceProfileId {
    type Error = ToleranceError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(&value)
    }
}

impl From<ToleranceProfileId> for String {
    fn from(value: ToleranceProfileId) -> String {
        value.0
    }
}

impl fmt::Display for ToleranceProfileId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Who/what authorised the numeric values of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToleranceAuthority {
    /// Floating-point robustness defaults for synthetic/dev work only.
    EngineeringNumericDefault,
    /// Approved by a Pattern SME for production use (never set by code).
    PatternSmeApproved,
}

/// Reference to a profile, recorded on every derived artifact.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToleranceProfileRef {
    pub profile_id: ToleranceProfileId,
    pub version: u32,
}

/// A complete, explicit, versioned tolerance profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToleranceProfile {
    pub profile_id: ToleranceProfileId,
    pub version: u32,
    pub authority: ToleranceAuthority,
    /// Two points closer than this are the same point.
    pub point_coincidence_mm: f64,
    /// Maximum gap between consecutive segment end/start in a closed loop.
    pub loop_closure_mm: f64,
    /// Segments shorter than this are degenerate.
    pub min_segment_length_mm: f64,
    /// Curve-parameter equality epsilon (dimensionless, in [0,1] space).
    pub parameter_epsilon: f64,
    /// Angular equality epsilon in radians.
    pub angle_epsilon_rad: f64,
    /// Max chord deviation when flattening curves for intersection tests.
    pub flattening_deviation_mm: f64,
    /// Coordinate magnitude budget; values beyond are rejected as hostile/corrupt.
    pub max_abs_coordinate_mm: f64,
}

impl ToleranceProfile {
    /// Built-in synthetic/dev profile. Numerical robustness only — see module docs.
    pub fn synthetic_dev() -> Self {
        Self {
            profile_id: ToleranceProfileId::new("SYNTHETIC_DEV").expect("static id"),
            version: 1,
            authority: ToleranceAuthority::EngineeringNumericDefault,
            point_coincidence_mm: 1.0e-3,
            loop_closure_mm: 1.0e-3,
            min_segment_length_mm: 1.0e-2,
            parameter_epsilon: 1.0e-9,
            angle_epsilon_rad: 1.0e-9,
            flattening_deviation_mm: 1.0e-2,
            max_abs_coordinate_mm: 1.0e5,
        }
    }

    pub fn reference(&self) -> ToleranceProfileRef {
        ToleranceProfileRef {
            profile_id: self.profile_id.clone(),
            version: self.version,
        }
    }

    /// Check that every field is finite/positive and mutually consistent.
    pub fn validate(&self) -> Result<(), ToleranceError> {
        let fields: [(&'static str, f64); 7] = [
            ("point_coincidence_mm", self.point_coincidence_mm),
            ("loop_closure_mm", self.loop_closure_mm),
            ("min_segment_length_mm", self.min_segment_length_mm),
            ("parameter_epsilon", self.parameter_epsilon),
            ("angle_epsilon_rad", self.angle_epsilon_rad),
            ("flattening_deviation_mm", self.flattening_deviation_mm),
            ("max_abs_coordinate_mm", self.max_abs_coordinate_mm),
        ];
        for (field, value) in fields {
            if !(value.is_finite() && value > 0.0) {
                return Err(ToleranceError::NonPositive { field, value });
            }
        }
        if self.version == 0 {
            return Err(ToleranceError::Inconsistent("version must be >= 1"));
        }
        if self.min_segment_length_mm < self.point_coincidence_mm {
            return Err(ToleranceError::Inconsistent(
                "min_segment_length_mm must be >= point_coincidence_mm",
            ));
        }
        if self.parameter_epsilon >= 1.0 {
            return Err(ToleranceError::Inconsistent(
                "parameter_epsilon must be < 1",
            ));
        }
        Ok(())
    }

    pub fn points_coincide(&self, a: &Point2, b: &Point2) -> bool {
        a.distance(b).get() <= self.point_coincidence_mm
    }

    pub fn closes(&self, a: &Point2, b: &Point2) -> bool {
        a.distance(b).get() <= self.loop_closure_mm
    }

    pub fn lengths_equal(&self, a_mm: f64, b_mm: f64) -> bool {
        (a_mm - b_mm).abs() <= self.point_coincidence_mm
    }

    pub fn is_degenerate_length(&self, length_mm: f64) -> bool {
        length_mm < self.min_segment_length_mm
    }

    pub fn within_coordinate_budget(&self, p: &Point2) -> bool {
        p.x().abs() <= self.max_abs_coordinate_mm && p.y().abs() <= self.max_abs_coordinate_mm
    }
}

/// Registry of known profiles keyed by `(id, version)`.
#[derive(Debug, Clone, Default)]
pub struct ToleranceRegistry {
    profiles: BTreeMap<(ToleranceProfileId, u32), ToleranceProfile>,
}

impl ToleranceRegistry {
    /// Registry containing only the built-in synthetic profile.
    pub fn with_builtin() -> Self {
        let mut r = Self::default();
        r.register(ToleranceProfile::synthetic_dev())
            .expect("builtin profile is valid");
        r
    }

    pub fn register(&mut self, profile: ToleranceProfile) -> Result<(), ToleranceError> {
        profile.validate()?;
        let key = (profile.profile_id.clone(), profile.version);
        if self.profiles.contains_key(&key) {
            // Profiles are immutable once registered: a change needs a new version.
            return Err(ToleranceError::Duplicate(key.0.to_string(), key.1));
        }
        self.profiles.insert(key, profile);
        Ok(())
    }

    pub fn resolve(&self, r: &ToleranceProfileRef) -> Result<&ToleranceProfile, ToleranceError> {
        self.profiles
            .get(&(r.profile_id.clone(), r.version))
            .ok_or_else(|| ToleranceError::Unknown(r.profile_id.to_string(), r.version))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_profile_is_valid_and_not_production() {
        let p = ToleranceProfile::synthetic_dev();
        p.validate().unwrap();
        assert_eq!(p.authority, ToleranceAuthority::EngineeringNumericDefault);
    }

    #[test]
    fn ids_are_constrained() {
        assert!(ToleranceProfileId::new("SYNTHETIC_DEV").is_ok());
        assert!(ToleranceProfileId::new("lower").is_err());
        assert!(ToleranceProfileId::new("1ABC").is_err());
        assert!(ToleranceProfileId::new("A").is_err());
    }

    #[test]
    fn invalid_values_are_rejected() {
        let mut p = ToleranceProfile::synthetic_dev();
        p.loop_closure_mm = 0.0;
        assert!(matches!(
            p.validate(),
            Err(ToleranceError::NonPositive { .. })
        ));
        let mut p = ToleranceProfile::synthetic_dev();
        p.point_coincidence_mm = f64::NAN;
        assert!(p.validate().is_err());
        let mut p = ToleranceProfile::synthetic_dev();
        p.min_segment_length_mm = 1e-6;
        assert!(matches!(p.validate(), Err(ToleranceError::Inconsistent(_))));
    }

    #[test]
    fn registry_resolves_and_refuses_overwrite() {
        let mut r = ToleranceRegistry::with_builtin();
        let reference = ToleranceProfile::synthetic_dev().reference();
        assert!(r.resolve(&reference).is_ok());
        assert!(matches!(
            r.register(ToleranceProfile::synthetic_dev()),
            Err(ToleranceError::Duplicate(..))
        ));
        let missing = ToleranceProfileRef {
            profile_id: ToleranceProfileId::new("NOPE").unwrap(),
            version: 1,
        };
        assert!(r.resolve(&missing).is_err());
    }

    #[test]
    fn comparisons_use_profile() {
        let p = ToleranceProfile::synthetic_dev();
        let a = Point2::new(0.0, 0.0).unwrap();
        let b = Point2::new(0.0005, 0.0).unwrap();
        let c = Point2::new(0.01, 0.0).unwrap();
        assert!(p.points_coincide(&a, &b));
        assert!(!p.points_coincide(&a, &c));
        assert!(p.is_degenerate_length(0.005));
    }

    #[test]
    fn matches_committed_contract_fixture() {
        // Cross-language contract: the Rust type and the JSON Schema fixture agree.
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../fixtures/contracts/tolerance-profile/valid/synthetic_dev_v1.json"
        ))
        .unwrap();
        assert_eq!(
            serde_json::to_value(ToleranceProfile::synthetic_dev()).unwrap(),
            fixture
        );
    }

    #[test]
    fn json_round_trip() {
        let p = ToleranceProfile::synthetic_dev();
        let s = serde_json::to_string(&p).unwrap();
        let back: ToleranceProfile = serde_json::from_str(&s).unwrap();
        assert_eq!(back, p);
    }
}
