//! Canonical synthetic Module 2 inputs — `SYNTHETIC_NOT_FOR_PRODUCTION`.
//! Shared by tests, contract fixtures and the Phase 1 mock trouser fixture.

use crate::block::*;
use crate::body::*;
use crate::style::*;
use pattern_domain::{
    ActorId, Anchor, AnchorId, AnchorKind, AnchorRef, BlockId, BodyProfileId, CurveLoop,
    CurveSegment, DeterministicIdSource, ExtensionMap, FeatureId, FeatureKind, GarmentModel,
    GrainDefinition, GrainRotation, LifecycleStatus, LoopId, MaterialDefinition, MaterialId,
    MirrorPolicy, ModelId, Orientation, PatternFeature, PatternPiece, PatternProject, PieceId,
    Point2, ProjectId, Provenance, ProvenanceSource, RecipeId, RestrictionLabel, RevisionId,
    RightsRecordId, SegmentGeometry, SegmentId, SegmentRole, StyleSpecId, TenantId,
    ToleranceProfile, CGDM_SCHEMA_VERSION,
};
use std::collections::BTreeMap;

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

/// Confirmed synthetic trouser style (flat front, regular fit).
pub fn style_spec() -> StyleSpec {
    let mut ids = DeterministicIdSource::new("mock-trouser-style");
    let a = |code: &str, value: &str| StyleAttribute {
        code: code.into(),
        value: StyleValue::Text(value.into()),
        source_kind: StyleSourceKind::Manual,
        confidence: 1.0,
        evidence_ref: None,
        confirmed: true,
    };
    StyleSpec {
        style_spec_id: StyleSpecId::generate(&mut ids),
        schema_version: STYLE_SPEC_SCHEMA_VERSION.into(),
        revision_id: RevisionId::generate(&mut ids),
        tenant_id: tenant(),
        garment_family: GarmentFamily::Trouser,
        status: StyleStatus::Confirmed,
        attributes: vec![
            a("front_style", "flat_front"),
            a("fit_category", "regular"),
            a("closure", "zip_fly"),
        ],
        reference_asset_ids: vec![],
        notes: Some("SYNTHETIC_NOT_FOR_PRODUCTION".into()),
    }
}

fn provenance() -> Provenance {
    Provenance {
        source: ProvenanceSource::SyntheticFixture,
        created_by: operator(),
        engine_version: "synthetic".into(),
        input_revisions: vec![],
        restriction_labels: vec![RestrictionLabel::SyntheticNotForProduction],
    }
}

/// Outline points for the mock pieces, counter-clockwise (x right, y up, mm).
/// Pure pipeline test geometry: a trouser-like silhouette so operators can
/// recognise front/back, with no drafting method behind any coordinate.
pub const MOCK_FRONT: [(&str, f64, f64); 9] = [
    ("side_hem", 0.0, 0.0),
    ("inseam_hem", 220.0, 0.0),
    ("inseam_knee", 235.0, 480.0),
    ("crotch_point", 320.0, 760.0),
    ("centre_seat", 270.0, 820.0),
    ("waist_centre", 265.0, 1000.0),
    ("waist_side", 20.0, 1000.0),
    ("side_hip", -5.0, 820.0),
    ("side_knee", 10.0, 480.0),
];

pub const MOCK_BACK: [(&str, f64, f64); 9] = [
    ("side_hem", 0.0, 0.0),
    ("inseam_hem", 250.0, 0.0),
    ("inseam_knee", 270.0, 480.0),
    ("crotch_point", 400.0, 740.0),
    ("centre_seat", 310.0, 830.0),
    ("waist_centre", 300.0, 1030.0),
    ("waist_side", 10.0, 1000.0),
    ("side_hip", -15.0, 820.0),
    ("side_knee", 5.0, 480.0),
];

fn p2(x: f64, y: f64) -> Point2 {
    Point2::new(x, y).expect("finite")
}

fn mock_piece(
    ids: &mut DeterministicIdSource,
    code: &str,
    outline: &[(&str, f64, f64)],
    dx: f64,
    material: MaterialId,
) -> PatternPiece {
    let anchors: Vec<Anchor> = outline
        .iter()
        .map(|(c, x, y)| Anchor {
            anchor_id: AnchorId::generate(ids),
            kind: AnchorKind::Vertex,
            semantic_code: Some((*c).into()),
            position: p2(x + dx, *y),
        })
        .collect();
    let segments: Vec<CurveSegment> = (0..anchors.len())
        .map(|i| CurveSegment {
            segment_id: SegmentId::generate(ids),
            role: SegmentRole::Perimeter,
            start_anchor: anchors[i].anchor_id,
            end_anchor: anchors[(i + 1) % anchors.len()].anchor_id,
            geometry: SegmentGeometry::Line,
        })
        .collect();
    let loop_ids = segments.iter().map(|s| s.segment_id).collect();
    // Knee notches at the knee anchors (anchor-attached, not parameter-attached).
    let knee = |code: &str| {
        anchors
            .iter()
            .find(|a| a.semantic_code.as_deref() == Some(code))
            .expect("knee")
            .anchor_id
    };
    let features = vec![
        PatternFeature {
            feature_id: FeatureId::generate(ids),
            kind: FeatureKind::Notch,
            semantic_code: "side_knee_notch".into(),
            anchor: AnchorRef::Anchor {
                anchor_id: knee("side_knee"),
            },
            segment_ids: vec![],
            attributes: BTreeMap::new(),
        },
        PatternFeature {
            feature_id: FeatureId::generate(ids),
            kind: FeatureKind::Notch,
            semantic_code: "inseam_knee_notch".into(),
            anchor: AnchorRef::Anchor {
                anchor_id: knee("inseam_knee"),
            },
            segment_ids: vec![],
            attributes: BTreeMap::new(),
        },
    ];
    let mut piece = PatternPiece {
        piece_id: PieceId::generate(ids),
        revision_id: RevisionId::generate(ids),
        name: format!("Mock trouser {code} (synthetic)"),
        piece_code: code.into(),
        material_ref: material,
        cut_quantity: 2,
        mirror_policy: MirrorPolicy::Pair,
        anchors,
        segments,
        sew_perimeter: CurveLoop {
            loop_id: LoopId::generate(ids),
            segment_ids: loop_ids,
            orientation: Orientation::CounterClockwise,
            closure_tolerance: ToleranceProfile::synthetic_dev().reference(),
        },
        seam_allowances: vec![],
        features,
        grain: GrainDefinition {
            start: p2(dx + 130.0, 100.0),
            end: p2(dx + 130.0, 900.0),
            rotation_policy: GrainRotation::Allow180,
        },
        annotations: vec![],
        provenance: provenance(),
        extensions: ExtensionMap::default(),
    };
    piece.normalise();
    piece
}

/// The Phase 1 mock trouser base pattern (front + back, line segments only).
pub fn mock_trouser_base() -> PatternProject {
    let mut ids = DeterministicIdSource::new("mock-trouser-base");
    let material = MaterialId::generate(&mut ids);
    let front = mock_piece(&mut ids, "front", &MOCK_FRONT, 0.0, material);
    let back = mock_piece(&mut ids, "back", &MOCK_BACK, 600.0, material);
    let mut project = PatternProject {
        project_id: ProjectId::generate(&mut ids),
        schema_version: CGDM_SCHEMA_VERSION.into(),
        tenant_id: tenant(),
        revision_id: RevisionId::generate(&mut ids),
        parent_revision_id: None,
        status: LifecycleStatus::Working,
        name: "Mock trouser block — SYNTHETIC_NOT_FOR_PRODUCTION".into(),
        garment_models: vec![GarmentModel {
            model_id: ModelId::generate(&mut ids),
            style_code: "mock_trouser".into(),
            garment_family: "trouser".into(),
            base_size: "synthetic_base".into(),
            piece_ids: vec![front.piece_id, back.piece_id],
        }],
        materials: vec![MaterialDefinition {
            material_id: material,
            code: "self_fabric".into(),
            name: "Self fabric".into(),
        }],
        pieces: vec![front, back],
        provenance: provenance(),
        extensions: ExtensionMap::default(),
    };
    project.normalise();
    project
}

pub fn recipe_ref() -> RecipeRef {
    let mut ids = DeterministicIdSource::new("mock-trouser-recipe");
    RecipeRef {
        id: RecipeId::generate(&mut ids),
        revision_id: RevisionId::generate(&mut ids),
    }
}

/// Candidate (never approvable) synthetic block manifest.
pub fn block_manifest() -> BlockTemplateManifest {
    let mut ids = DeterministicIdSource::new("mock-trouser-block");
    BlockTemplateManifest {
        block_id: BlockId::generate(&mut ids),
        revision_id: RevisionId::generate(&mut ids),
        schema_version: BLOCK_TEMPLATE_SCHEMA_VERSION.into(),
        tenant_scope: "global".into(),
        garment_family: GarmentFamily::Trouser,
        component: Some("trouser_pair".into()),
        drafting_method: DraftingMethod {
            method_id: "synthetic_mock_method".into(),
            version: "0.1".into(),
        },
        supported_measurement_ranges: BTreeMap::from([
            (
                "synthetic_girth_a".into(),
                MeasurementRange {
                    minimum_mm: 700.0,
                    maximum_mm: 1100.0,
                },
            ),
            (
                "synthetic_girth_b".into(),
                MeasurementRange {
                    minimum_mm: 800.0,
                    maximum_mm: 1300.0,
                },
            ),
            (
                "synthetic_length_a".into(),
                MeasurementRange {
                    minimum_mm: 900.0,
                    maximum_mm: 1200.0,
                },
            ),
        ]),
        required_measurements: vec![
            "synthetic_girth_a".into(),
            "synthetic_girth_b".into(),
            "synthetic_length_a".into(),
        ],
        optional_measurements: vec!["synthetic_length_b".into()],
        fit_category: Some("regular".into()),
        ease_policy_id: None,
        fabric_assumptions: vec![],
        recipe_ref: recipe_ref(),
        compatible_rule_set_refs: vec![],
        pom_codes: vec![],
        status: BlockStatus::Candidate,
        rights_record_id: RightsRecordId::generate(&mut ids),
        restriction_labels: vec![RestrictionLabel::SyntheticNotForProduction],
        base_pattx_sha256: None,
    }
}

pub fn block_entry() -> CatalogueEntry {
    CatalogueEntry {
        manifest: block_manifest(),
        base: mock_trouser_base(),
    }
}
