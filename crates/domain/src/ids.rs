//! Canonical identifiers (FND-030).
//!
//! Every identifier is a distinct newtype over a UUID so that a `PieceId` can
//! never be passed where a `SegmentId` is expected. Identifiers serialize as the
//! canonical lowercase hyphenated UUID string.
//!
//! Identity generation is explicit: callers obtain IDs from an [`IdSource`].
//! Deterministic replay and fixtures use [`DeterministicIdSource`]; interactive
//! sessions use [`RandomIdSource`]. Commands always carry the IDs they create so
//! that replay never re-generates identity.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

/// Error returned when parsing an identifier from text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdError {
    #[error("invalid identifier '{0}': not a canonical UUID")]
    Invalid(String),
    #[error("the nil UUID is not a valid identifier")]
    Nil,
}

macro_rules! typed_id {
    ($(#[$meta:meta])* $name:ident, $prefix:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(Uuid);

        impl $name {
            /// Kind label used in diagnostics and deterministic derivation.
            pub const KIND: &'static str = $prefix;

            /// Wrap an existing UUID. Rejects the nil UUID.
            pub fn from_uuid(uuid: Uuid) -> Result<Self, IdError> {
                if uuid.is_nil() {
                    return Err(IdError::Nil);
                }
                Ok(Self(uuid))
            }

            pub fn as_uuid(&self) -> &Uuid {
                &self.0
            }

            /// Generate a new identifier from an explicit source.
            pub fn generate(source: &mut dyn IdSource) -> Self {
                Self(source.next_uuid(Self::KIND))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0.hyphenated())
            }
        }

        impl FromStr for $name {
            type Err = IdError;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let uuid = Uuid::parse_str(s).map_err(|_| IdError::Invalid(s.to_owned()))?;
                // Only the canonical lowercase hyphenated form is accepted so that
                // serialization is byte-stable and round-trips exactly.
                if uuid.hyphenated().to_string() != s {
                    return Err(IdError::Invalid(s.to_owned()));
                }
                Self::from_uuid(uuid)
            }
        }

        impl TryFrom<String> for $name {
            type Error = IdError;
            fn try_from(value: String) -> Result<Self, Self::Error> {
                value.parse()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> String {
                value.to_string()
            }
        }
    };
}

typed_id!(/// Tenant (organisation) identity. There is no default tenant.
    TenantId, "tenant");
typed_id!(/// Human or service actor identity.
    ActorId, "actor");
typed_id!(/// Pattern project identity.
    ProjectId, "project");
typed_id!(/// Immutable revision identity of a project or asset.
    RevisionId, "revision");
typed_id!(/// Garment model identity inside a project.
    ModelId, "model");
typed_id!(/// Pattern piece identity.
    PieceId, "piece");
typed_id!(/// Curve segment identity.
    SegmentId, "segment");
typed_id!(/// Semantic anchor (named point) identity.
    AnchorId, "anchor");
typed_id!(/// Pattern feature identity (notch, drill, dart, internal line ...).
    FeatureId, "feature");
typed_id!(/// Curve loop identity.
    LoopId, "loop");
typed_id!(/// Material definition identity.
    MaterialId, "material");
typed_id!(/// Annotation identity.
    AnnotationId, "annotation");
typed_id!(/// Domain command identity (used for idempotent replay).
    CommandId, "command");
typed_id!(/// Body profile identity (Module 2).
    BodyProfileId, "body_profile");
typed_id!(/// Style specification identity (Module 2).
    StyleSpecId, "style_spec");
typed_id!(/// Block template identity (Module 2 catalogue).
    BlockId, "block");
typed_id!(/// Drafting recipe identity.
    RecipeId, "recipe");
typed_id!(/// Alteration rule identity.
    RuleId, "rule");
typed_id!(/// Rights record identity.
    RightsRecordId, "rights_record");
typed_id!(/// Generation plan identity.
    PlanId, "plan");
typed_id!(/// Report identity (generation / validation).
    ReportId, "report");

/// A source of UUIDs. Implementations must never return the nil UUID.
pub trait IdSource {
    fn next_uuid(&mut self, kind: &str) -> Uuid;
}

/// Deterministic identifier source for fixtures, tests and replay.
///
/// UUIDs are derived as UUIDv5 over `(namespace, kind, counter)` so that the
/// same seed always yields the same identities on every platform.
#[derive(Debug, Clone)]
pub struct DeterministicIdSource {
    namespace: Uuid,
    counter: u64,
}

impl DeterministicIdSource {
    pub fn new(seed: &str) -> Self {
        Self {
            namespace: Uuid::new_v5(
                &Uuid::NAMESPACE_URL,
                format!("pattern-cad:{seed}").as_bytes(),
            ),
            counter: 0,
        }
    }
}

impl IdSource for DeterministicIdSource {
    fn next_uuid(&mut self, kind: &str) -> Uuid {
        self.counter += 1;
        Uuid::new_v5(
            &self.namespace,
            format!("{kind}:{}", self.counter).as_bytes(),
        )
    }
}

/// Random (UUIDv4) identifier source for interactive sessions.
#[derive(Debug, Default, Clone, Copy)]
pub struct RandomIdSource;

impl IdSource for RandomIdSource {
    fn next_uuid(&mut self, _kind: &str) -> Uuid {
        Uuid::new_v4()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_source_is_reproducible() {
        let mut a = DeterministicIdSource::new("fixture");
        let mut b = DeterministicIdSource::new("fixture");
        for _ in 0..100 {
            assert_eq!(PieceId::generate(&mut a), PieceId::generate(&mut b));
        }
    }

    #[test]
    fn different_kinds_differ() {
        let mut a = DeterministicIdSource::new("fixture");
        let mut b = DeterministicIdSource::new("fixture");
        let p = PieceId::generate(&mut a);
        let s = SegmentId::generate(&mut b);
        assert_ne!(p.as_uuid(), s.as_uuid());
    }

    #[test]
    fn serde_round_trip_is_canonical_string() {
        let mut src = DeterministicIdSource::new("x");
        let id = AnchorId::generate(&mut src);
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{id}\""));
        let back: AnchorId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, id);
    }

    #[test]
    fn rejects_nil_and_non_canonical() {
        assert_eq!(
            "00000000-0000-0000-0000-000000000000".parse::<TenantId>(),
            Err(IdError::Nil)
        );
        // Uppercase and braced forms are not canonical.
        assert!("A1A2A3A4-B1B2-C1C2-D1D2-D3D4D5D6D7D8"
            .parse::<TenantId>()
            .is_err());
        assert!("{a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8}"
            .parse::<TenantId>()
            .is_err());
        assert!("not-a-uuid".parse::<TenantId>().is_err());
        assert!(serde_json::from_str::<TenantId>("\"\"").is_err());
    }
}
