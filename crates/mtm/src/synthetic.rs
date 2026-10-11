//! Canonical synthetic Module 2 inputs — `SYNTHETIC_NOT_FOR_PRODUCTION`.
//! Shared by tests, contract fixtures and the Phase 1 mock trouser fixture.

use crate::body::*;
use pattern_domain::{ActorId, BodyProfileId, DeterministicIdSource, RevisionId, TenantId};

pub const SEED: &str = "mock-trouser-phase1";

pub fn ids() -> DeterministicIdSource {
    DeterministicIdSource::new(SEED)
}

pub fn tenant() -> TenantId {
    TenantId::generate(&mut DeterministicIdSource::new("mock-trouser-tenant"))
}

pub fn operator() -> ActorId {
    ActorId::generate(&mut DeterministicIdSource::new("mock-trouser-operator"))
}

fn manual(code: &str, value_mm: f64) -> Measurement {
    Measurement {
        code: code.into(),
        value_mm,
        side: None,
        original_value: Some(OriginalValue::Number(value_mm / 10.0)),
        original_unit: Some(OriginalUnit::Cm),
        source: Source {
            kind: SourceKind::Manual,
            confidence: 1.0,
            evidence_ref: None,
            confirmed_by: Some(operator()),
        },
    }
}

/// Confirmed synthetic body profile (values are arbitrary pipeline inputs).
pub fn body_profile() -> BodyProfile {
    let mut ids = DeterministicIdSource::new("mock-trouser-body");
    BodyProfile {
        profile_id: BodyProfileId::generate(&mut ids),
        schema_version: BODY_PROFILE_SCHEMA_VERSION.into(),
        revision_id: RevisionId::generate(&mut ids),
        tenant_id: tenant(),
        status: ProfileStatus::Confirmed,
        measurements: vec![
            manual("synthetic_girth_a", 840.0),
            manual("synthetic_girth_b", 1000.0),
            manual("synthetic_length_a", 1060.0),
            manual("synthetic_length_b", 270.0),
        ],
        observations: vec![Observation {
            code: "synthetic_class_c".into(),
            value: "variant_one".into(),
            side: None,
            source: Source {
                kind: SourceKind::Manual,
                confidence: 1.0,
                evidence_ref: None,
                confirmed_by: Some(operator()),
            },
        }],
        asymmetry_present: false,
        captured_at: Some("2026-10-11T10:00:00Z".into()),
    }
}
