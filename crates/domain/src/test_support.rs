//! Synthetic builders for unit tests (SYNTHETIC_NOT_FOR_PRODUCTION).

use crate::ids::*;
use crate::model::*;
use crate::piece::*;

pub struct Fx {
    pub ids: DeterministicIdSource,
    pub actor: ActorId,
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
            engine_version: "test".into(),
            input_revisions: vec![],
            restriction_labels: vec![RestrictionLabel::SyntheticNotForProduction],
        }
    }

    pub fn piece(&mut self, code: &str, material: MaterialId) -> PatternPiece {
        PatternPiece {
            piece_id: PieceId::generate(&mut self.ids),
            revision_id: RevisionId::generate(&mut self.ids),
            name: format!("Synthetic {code}"),
            piece_code: code.into(),
            material_ref: material,
            cut_quantity: 2,
            mirror_policy: MirrorPolicy::Pair,
            provenance: self.provenance(),
            extensions: ExtensionMap::default(),
        }
    }

    pub fn project(&mut self) -> PatternProject {
        let material = MaterialId::generate(&mut self.ids);
        let front = self.piece("front", material);
        let back = self.piece("back", material);
        let mut p = PatternProject {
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
        p.normalise();
        p
    }
}
