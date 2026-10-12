//! Synthetic fixture builders — `SYNTHETIC_NOT_FOR_PRODUCTION`.
//!
//! Available to this crate's tests and, through the `test-fixtures` feature, to
//! other crates' tests only. Coordinates are arbitrary pipeline test values and
//! have no tailoring meaning (Phase 1 "Mock Trouser Block and Synthetic Fixtures").

use crate::ids::*;
use crate::model::*;
use crate::piece::*;
use crate::tolerance::ToleranceProfile;
use crate::units::Point2;
use std::collections::BTreeMap;

pub struct Fx {
    pub ids: DeterministicIdSource,
    pub actor: ActorId,
}

fn p(x: f64, y: f64) -> Point2 {
    Point2::new(x, y).expect("finite")
}

impl Fx {
    pub fn new(seed: &str) -> Self {
        let mut ids = DeterministicIdSource::new(seed);
        let actor = ActorId::generate(&mut ids);
        Self { ids, actor }
    }

    pub fn provenance(&self) -> Provenance {
        Provenance {
            source: ProvenanceSource::SyntheticFixture,
            created_by: self.actor,
            engine_version: "synthetic".into(),
            input_revisions: vec![],
            restriction_labels: vec![RestrictionLabel::SyntheticNotForProduction],
        }
    }

    fn anchor(&mut self, code: &str, kind: AnchorKind, x: f64, y: f64) -> Anchor {
        Anchor {
            anchor_id: AnchorId::generate(&mut self.ids),
            kind,
            semantic_code: Some(code.into()),
            position: p(x, y),
        }
    }

    fn seg(&mut self, a: &Anchor, b: &Anchor, geometry: SegmentGeometry) -> CurveSegment {
        CurveSegment {
            segment_id: SegmentId::generate(&mut self.ids),
            role: SegmentRole::Perimeter,
            start_anchor: a.anchor_id,
            end_anchor: b.anchor_id,
            geometry,
        }
    }

    /// A four-sided synthetic panel (three lines, one cubic) with a notch,
    /// a POM anchor, grain and an annotation. Counter-clockwise, y up.
    pub fn piece(&mut self, code: &str, material: MaterialId, dx: f64) -> PatternPiece {
        let a = self.anchor("corner_a", AnchorKind::Vertex, dx, 0.0);
        let b = self.anchor("corner_b", AnchorKind::Vertex, dx + 300.0, 0.0);
        let c = self.anchor("corner_c", AnchorKind::Vertex, dx + 320.0, 1000.0);
        let d = self.anchor("corner_d", AnchorKind::Vertex, dx - 10.0, 1000.0);
        let e = self.anchor("pom_station_1", AnchorKind::NamedPoint, dx + 150.0, 500.0);
        let ab = self.seg(&a, &b, SegmentGeometry::Line);
        let bc = self.seg(&b, &c, SegmentGeometry::Line);
        let cd = self.seg(
            &c,
            &d,
            SegmentGeometry::CubicBezier {
                control_1: p(dx + 220.0, 1040.0),
                control_2: p(dx + 90.0, 1040.0),
            },
        );
        let da = self.seg(&d, &a, SegmentGeometry::Line);
        let loop_ids = vec![ab.segment_id, bc.segment_id, cd.segment_id, da.segment_id];
        let notch = PatternFeature {
            feature_id: FeatureId::generate(&mut self.ids),
            kind: FeatureKind::Notch,
            semantic_code: "side_notch".into(),
            anchor: AnchorRef::SegmentParameter {
                segment_id: bc.segment_id,
                t: 0.5,
            },
            segment_ids: vec![],
            attributes: BTreeMap::new(),
        };
        let pom = PatternFeature {
            feature_id: FeatureId::generate(&mut self.ids),
            kind: FeatureKind::PointOfMeasureAnchor,
            semantic_code: "pom_station_1".into(),
            anchor: AnchorRef::Anchor {
                anchor_id: e.anchor_id,
            },
            segment_ids: vec![],
            attributes: BTreeMap::new(),
        };
        let label = Annotation {
            annotation_id: AnnotationId::generate(&mut self.ids),
            key: "restriction".into(),
            value: SYNTHETIC_NOT_FOR_PRODUCTION.into(),
            placement: AnchorRef::Anchor {
                anchor_id: e.anchor_id,
            },
        };
        let mut piece = PatternPiece {
            piece_id: PieceId::generate(&mut self.ids),
            revision_id: RevisionId::generate(&mut self.ids),
            name: format!("Synthetic {code}"),
            piece_code: code.into(),
            material_ref: material,
            cut_quantity: 2,
            mirror_policy: MirrorPolicy::Pair,
            anchors: vec![a, b, c, d, e],
            segments: vec![ab, bc, cd, da],
            sew_perimeter: CurveLoop {
                loop_id: LoopId::generate(&mut self.ids),
                segment_ids: loop_ids,
                orientation: Orientation::CounterClockwise,
                closure_tolerance: ToleranceProfile::synthetic_dev().reference(),
            },
            seam_allowances: vec![],
            features: vec![notch, pom],
            grain: GrainDefinition {
                start: p(dx + 150.0, 100.0),
                end: p(dx + 150.0, 900.0),
                rotation_policy: GrainRotation::Allow180,
            },
            annotations: vec![label],
            provenance: self.provenance(),
            extensions: ExtensionMap::default(),
        };
        piece.normalise();
        piece
    }

    /// Two-piece synthetic project.
    pub fn project(&mut self) -> PatternProject {
        let material = MaterialId::generate(&mut self.ids);
        let front = self.piece("front", material, 0.0);
        let back = self.piece("back", material, 500.0);
        let mut project = PatternProject {
            project_id: ProjectId::generate(&mut self.ids),
            schema_version: CGDM_SCHEMA_VERSION.into(),
            tenant_id: TenantId::generate(&mut self.ids),
            revision_id: RevisionId::generate(&mut self.ids),
            parent_revision_id: None,
            status: LifecycleStatus::Working,
            name: "Synthetic project".into(),
            garment_models: vec![GarmentModel {
                model_id: ModelId::generate(&mut self.ids),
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
            provenance: self.provenance(),
            extensions: ExtensionMap::default(),
        };
        project.normalise();
        project
    }
}
