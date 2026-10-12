//! CGDM v0.1 pattern piece and its semantics (P1-011 identity, P1-012 semantics).
//!
//! Geometry is stored as semantic anchors (named points in millimetres) joined by
//! curve segments that reference anchors by ID. Segment endpoints are therefore
//! *shared* anchors: moving an anchor moves every segment end attached to it, and
//! loop connectivity is exact by identity rather than by floating-point proximity.
//! Algorithms over these types live in `pattern_geometry`.

use crate::ids::{
    AnchorId, AnnotationId, FeatureId, LoopId, MaterialId, PieceId, RevisionId, SegmentId,
};
use crate::model::{check_code, ExtensionMap, Provenance};
use crate::tolerance::ToleranceProfileRef;
use crate::units::Point2;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Whether and how a piece is cut mirrored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MirrorPolicy {
    /// Cut exactly as drawn.
    None,
    /// Cut as a left/right pair (one drawn, one mirrored).
    Pair,
    /// Drawn as half; unfolded about a fold line when cut.
    OnFold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorKind {
    /// Endpoint shared by one or more segments.
    Vertex,
    /// Free semantic point (e.g. a point-of-measure station).
    NamedPoint,
}

/// A stable, semantically identified point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    pub anchor_id: AnchorId,
    pub kind: AnchorKind,
    /// Garment-neutral semantic code (e.g. `waist_side`), unique within the piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semantic_code: Option<String>,
    pub position: Point2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentRole {
    /// Part of the sew perimeter.
    Perimeter,
    /// Internal production line (e.g. dart leg, pocket placement).
    Internal,
    /// Construction geometry; never production output.
    Construction,
}

/// Segment geometry. v0.1 supports straight lines and cubic Béziers; the
/// endpoints are the start/end anchors, controls are stored here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SegmentGeometry {
    Line,
    CubicBezier {
        control_1: Point2,
        control_2: Point2,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurveSegment {
    pub segment_id: SegmentId,
    pub role: SegmentRole,
    pub start_anchor: AnchorId,
    pub end_anchor: AnchorId,
    pub geometry: SegmentGeometry,
}

/// Seam allowance of one sew-perimeter segment (CGDM 0.1 additive field, ADR-0003).
///
/// The sew perimeter is the sewing line; the cut line is derived by offsetting
/// each segment outward by `width_mm` (0 = cut on the sewing line, e.g. a fold).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeamAllowance {
    pub segment_id: SegmentId,
    pub width_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    CounterClockwise,
    Clockwise,
}

/// Ordered, closed chain of segments in traversal order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurveLoop {
    pub loop_id: LoopId,
    pub segment_ids: Vec<SegmentId>,
    pub orientation: Orientation,
    pub closure_tolerance: ToleranceProfileRef,
}

/// Where a feature or annotation is attached: an anchor, or a parameter on a segment.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AnchorRef {
    Anchor { anchor_id: AnchorId },
    SegmentParameter { segment_id: SegmentId, t: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureKind {
    InternalLine,
    Notch,
    Drill,
    Dart,
    ConstructionLine,
    PointOfMeasureAnchor,
}

/// Scalar attribute value. Length-valued attributes must use a `_mm` key suffix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AttributeValue {
    Flag(bool),
    Number(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternFeature {
    pub feature_id: FeatureId,
    pub kind: FeatureKind,
    pub semantic_code: String,
    pub anchor: AnchorRef,
    /// Segments forming the feature (internal/construction lines, dart legs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub segment_ids: Vec<SegmentId>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, AttributeValue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrainRotation {
    Fixed,
    Allow180,
    Free,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrainDefinition {
    pub start: Point2,
    pub end: Point2,
    pub rotation_policy: GrainRotation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Annotation {
    pub annotation_id: AnnotationId,
    pub key: String,
    pub value: String,
    pub placement: AnchorRef,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternPiece {
    pub piece_id: PieceId,
    pub revision_id: RevisionId,
    /// Editable display name; never a key (FND-030).
    pub name: String,
    /// Stable machine code, e.g. `front`, `back`.
    pub piece_code: String,
    pub material_ref: MaterialId,
    pub cut_quantity: u16,
    pub mirror_policy: MirrorPolicy,
    /// Sorted by `anchor_id`.
    pub anchors: Vec<Anchor>,
    /// Sorted by `segment_id`.
    pub segments: Vec<CurveSegment>,
    pub sew_perimeter: CurveLoop,
    /// Optional per-segment seam allowances, sorted by `segment_id`. Empty = the
    /// piece carries no allowance information (cut line not defined).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seam_allowances: Vec<SeamAllowance>,
    /// Sorted by `feature_id`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<PatternFeature>,
    pub grain: GrainDefinition,
    /// Sorted by `annotation_id`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub annotations: Vec<Annotation>,
    pub provenance: Provenance,
    #[serde(default, skip_serializing_if = "ExtensionMap::is_empty")]
    pub extensions: ExtensionMap,
}

fn sorted_unique<T, K: Ord + Copy + std::fmt::Display>(
    items: &[T],
    key: impl Fn(&T) -> K,
    what: &str,
) -> Result<(), String> {
    for w in items.windows(2) {
        let (a, b) = (key(&w[0]), key(&w[1]));
        if a == b {
            return Err(format!("duplicate {what} id {a}"));
        }
        if a > b {
            return Err(format!("{what}s must be sorted by id"));
        }
    }
    Ok(())
}

impl PatternPiece {
    pub fn anchor(&self, id: AnchorId) -> Option<&Anchor> {
        self.anchors
            .binary_search_by(|a| a.anchor_id.cmp(&id))
            .ok()
            .map(|i| &self.anchors[i])
    }

    pub fn anchor_mut(&mut self, id: AnchorId) -> Option<&mut Anchor> {
        match self.anchors.binary_search_by(|a| a.anchor_id.cmp(&id)) {
            Ok(i) => Some(&mut self.anchors[i]),
            Err(_) => None,
        }
    }

    pub fn segment(&self, id: SegmentId) -> Option<&CurveSegment> {
        self.segments
            .binary_search_by(|s| s.segment_id.cmp(&id))
            .ok()
            .map(|i| &self.segments[i])
    }

    pub fn segment_mut(&mut self, id: SegmentId) -> Option<&mut CurveSegment> {
        match self.segments.binary_search_by(|s| s.segment_id.cmp(&id)) {
            Ok(i) => Some(&mut self.segments[i]),
            Err(_) => None,
        }
    }

    /// Restore canonical ordering of every ID-keyed collection.
    pub fn normalise(&mut self) {
        self.anchors.sort_by_key(|a| a.anchor_id);
        self.segments.sort_by_key(|s| s.segment_id);
        self.features.sort_by_key(|f| f.feature_id);
        self.annotations.sort_by_key(|a| a.annotation_id);
        self.seam_allowances.sort_by_key(|a| a.segment_id);
    }

    /// Seam allowance width of a segment, if the piece defines allowances.
    pub fn seam_allowance(&self, segment: SegmentId) -> Option<f64> {
        self.seam_allowances
            .binary_search_by_key(&segment, |a| a.segment_id)
            .ok()
            .map(|i| self.seam_allowances[i].width_mm)
    }

    fn check_ref(&self, r: &AnchorRef, owner: &str) -> Result<(), String> {
        match r {
            AnchorRef::Anchor { anchor_id } => self
                .anchor(*anchor_id)
                .map(|_| ())
                .ok_or_else(|| format!("{owner} references unknown anchor {anchor_id}")),
            AnchorRef::SegmentParameter { segment_id, t } => {
                if self.segment(*segment_id).is_none() {
                    return Err(format!("{owner} references unknown segment {segment_id}"));
                }
                if !(t.is_finite() && (0.0..=1.0).contains(t)) {
                    return Err(format!("{owner} segment parameter must be within [0, 1]"));
                }
                Ok(())
            }
        }
    }

    /// Piece-local structural integrity (identity, references, topology by ID).
    /// Geometric validity (closure distance, self-intersection, orientation,
    /// degeneracy) is checked by `pattern_geometry` against a tolerance profile.
    pub fn check_integrity(&self) -> Result<(), String> {
        check_code("piece_code", &self.piece_code).map_err(|e| e.to_string())?;
        if self.name.trim().is_empty() || self.name.len() > 200 {
            return Err("name must be 1..=200 characters".into());
        }
        if self.cut_quantity == 0 {
            return Err("cut_quantity must be >= 1".into());
        }
        if self.mirror_policy == MirrorPolicy::Pair && !self.cut_quantity.is_multiple_of(2) {
            return Err("mirror_policy 'pair' requires an even cut_quantity".into());
        }
        self.extensions.validate().map_err(|e| e.to_string())?;

        sorted_unique(&self.anchors, |a| a.anchor_id, "anchor")?;
        sorted_unique(&self.segments, |s| s.segment_id, "segment")?;
        sorted_unique(&self.features, |f| f.feature_id, "feature")?;
        sorted_unique(&self.annotations, |a| a.annotation_id, "annotation")?;

        let mut codes = BTreeSet::new();
        for a in &self.anchors {
            if let Some(code) = &a.semantic_code {
                check_code("anchor.semantic_code", code).map_err(|e| e.to_string())?;
                if !codes.insert(code.as_str()) {
                    return Err(format!("duplicate anchor semantic_code '{code}'"));
                }
            }
        }
        for s in &self.segments {
            for end in [s.start_anchor, s.end_anchor] {
                if self.anchor(end).is_none() {
                    return Err(format!(
                        "segment {} references unknown anchor {end}",
                        s.segment_id
                    ));
                }
            }
            if s.start_anchor == s.end_anchor {
                return Err(format!(
                    "segment {} starts and ends at the same anchor",
                    s.segment_id
                ));
            }
        }

        // Sew perimeter: existing, unique, perimeter-role segments, connected by
        // shared anchors and closed; every perimeter segment belongs to it.
        let ids = &self.sew_perimeter.segment_ids;
        if ids.len() < 2 {
            return Err("sew_perimeter needs at least 2 segments".into());
        }
        let mut in_loop = BTreeSet::new();
        for id in ids {
            let seg = self
                .segment(*id)
                .ok_or_else(|| format!("sew_perimeter references unknown segment {id}"))?;
            if seg.role != SegmentRole::Perimeter {
                return Err(format!(
                    "segment {id} in sew_perimeter must have role 'perimeter'"
                ));
            }
            if !in_loop.insert(*id) {
                return Err(format!("segment {id} appears twice in sew_perimeter"));
            }
        }
        for (i, id) in ids.iter().enumerate() {
            let next = ids[(i + 1) % ids.len()];
            let (a, b) = (
                self.segment(*id).expect("checked"),
                self.segment(next).expect("checked"),
            );
            if a.end_anchor != b.start_anchor {
                return Err(format!(
                    "sew_perimeter is not connected between segments {id} and {next}"
                ));
            }
        }
        if let Some(s) = self
            .segments
            .iter()
            .find(|s| s.role == SegmentRole::Perimeter && !in_loop.contains(&s.segment_id))
        {
            return Err(format!(
                "perimeter segment {} is not part of sew_perimeter",
                s.segment_id
            ));
        }

        for f in &self.features {
            check_code("feature.semantic_code", &f.semantic_code).map_err(|e| e.to_string())?;
            self.check_ref(&f.anchor, &format!("feature {}", f.feature_id))?;
            for sid in &f.segment_ids {
                if self.segment(*sid).is_none() {
                    return Err(format!(
                        "feature {} references unknown segment {sid}",
                        f.feature_id
                    ));
                }
            }
            for (k, v) in &f.attributes {
                check_code("feature.attribute", k).map_err(|e| e.to_string())?;
                if let AttributeValue::Number(n) = v {
                    if !n.is_finite() {
                        return Err(format!(
                            "feature {} attribute '{k}' must be finite",
                            f.feature_id
                        ));
                    }
                }
            }
        }
        for a in &self.annotations {
            check_code("annotation.key", &a.key).map_err(|e| e.to_string())?;
            self.check_ref(&a.placement, &format!("annotation {}", a.annotation_id))?;
        }
        if !self.seam_allowances.is_empty() {
            sorted_unique(
                &self.seam_allowances,
                |a| a.segment_id,
                "seam allowance segment",
            )?;
            for a in &self.seam_allowances {
                if !self.sew_perimeter.segment_ids.contains(&a.segment_id) {
                    return Err(format!(
                        "seam allowance references segment {} which is not on the sew perimeter",
                        a.segment_id
                    ));
                }
                if !(a.width_mm.is_finite() && a.width_mm >= 0.0) {
                    return Err(format!(
                        "seam allowance of segment {} must be a finite, non-negative width",
                        a.segment_id
                    ));
                }
            }
            if self.seam_allowances.len() != self.sew_perimeter.segment_ids.len() {
                return Err(
                    "seam allowances must cover every sew-perimeter segment (0 is allowed)".into(),
                );
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthetic::Fx;

    fn piece() -> (Fx, PatternPiece) {
        let mut fx = Fx::new("p1-012");
        let m = MaterialId::generate(&mut fx.ids);
        let p = fx.piece("front", m, 0.0);
        (fx, p)
    }

    fn err(p: &PatternPiece) -> String {
        p.check_integrity().expect_err("expected integrity failure")
    }

    #[test]
    fn synthetic_piece_is_valid() {
        piece().1.check_integrity().unwrap();
    }

    #[test]
    fn segment_json_is_tagged() {
        let (_, p) = piece();
        let v = serde_json::to_value(&p).unwrap();
        let kinds: Vec<&str> = v["segments"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["geometry"]["type"].as_str().unwrap())
            .collect();
        assert!(kinds.contains(&"line") && kinds.contains(&"cubic_bezier"));
    }

    #[test]
    fn rejects_open_or_disconnected_loop() {
        let (_, mut p) = piece();
        p.sew_perimeter.segment_ids.swap(0, 1);
        assert!(err(&p).contains("not connected"));
        let (_, mut p) = piece();
        p.sew_perimeter.segment_ids.pop();
        assert!(err(&p).contains("not connected") || err(&p).contains("not part of"));
    }

    #[test]
    fn rejects_repeated_or_foreign_segments_in_loop() {
        let (mut fx, mut p) = piece();
        let first = p.sew_perimeter.segment_ids[0];
        p.sew_perimeter.segment_ids.push(first);
        assert!(err(&p).contains("twice"));
        let (_, mut p2) = piece();
        p2.sew_perimeter.segment_ids[0] = SegmentId::generate(&mut fx.ids);
        assert!(err(&p2).contains("unknown segment"));
    }

    #[test]
    fn rejects_non_perimeter_role_in_loop() {
        let (_, mut p) = piece();
        let id = p.sew_perimeter.segment_ids[0];
        p.segment_mut(id).unwrap().role = SegmentRole::Construction;
        assert!(err(&p).contains("role 'perimeter'"));
    }

    #[test]
    fn rejects_dangling_feature_and_bad_parameter() {
        let (mut fx, mut p) = piece();
        p.features[0].anchor = AnchorRef::Anchor {
            anchor_id: AnchorId::generate(&mut fx.ids),
        };
        assert!(err(&p).contains("unknown anchor"));
        let (_, mut p) = piece();
        let seg = p.segments[0].segment_id;
        p.features[0].anchor = AnchorRef::SegmentParameter {
            segment_id: seg,
            t: 1.5,
        };
        assert!(err(&p).contains("[0, 1]"));
    }

    #[test]
    fn rejects_duplicate_semantic_codes_and_unsorted_ids() {
        let (_, mut p) = piece();
        p.anchors[1].semantic_code = p.anchors[0].semantic_code.clone();
        assert!(err(&p).contains("duplicate anchor semantic_code"));
        let (_, mut p) = piece();
        p.anchors.swap(0, 1);
        assert!(err(&p).contains("sorted"));
    }

    #[test]
    fn rejects_self_loop_segment() {
        let (_, mut p) = piece();
        let a = p.segments[0].start_anchor;
        p.segments[0].end_anchor = a;
        assert!(err(&p).contains("same anchor") || err(&p).contains("not connected"));
    }

    #[test]
    fn rejects_non_finite_attribute() {
        let (_, mut p) = piece();
        p.features[0]
            .attributes
            .insert("depth_mm".into(), AttributeValue::Number(f64::INFINITY));
        assert!(err(&p).contains("finite"));
    }

    #[test]
    fn seam_allowances_must_cover_the_perimeter_and_be_valid() {
        let (_, mut p) = piece();
        let ids = p.sew_perimeter.segment_ids.clone();
        p.seam_allowances = ids
            .iter()
            .map(|s| SeamAllowance {
                segment_id: *s,
                width_mm: 10.0,
            })
            .collect();
        p.normalise();
        p.check_integrity().unwrap();
        assert_eq!(p.seam_allowance(ids[0]), Some(10.0));
        let full = p.clone();
        p.seam_allowances.pop();
        assert!(err(&p).contains("cover every"));
        let mut q = full.clone();
        q.seam_allowances[0].width_mm = -1.0;
        assert!(err(&q).contains("non-negative"));
        let mut q = full.clone();
        q.seam_allowances[0].width_mm = f64::NAN;
        assert!(err(&q).contains("non-negative"));
        let mut q = full.clone();
        q.seam_allowances[0].segment_id =
            SegmentId::generate(&mut crate::ids::DeterministicIdSource::new("x"));
        q.normalise();
        assert!(err(&q).contains("not on the sew perimeter"));
        // Serialised only when present; round-trips.
        let json = serde_json::to_string(&full).unwrap();
        assert!(json.contains("seam_allowances"));
        let back: PatternPiece = serde_json::from_str(&json).unwrap();
        assert_eq!(back, full);
        let (_, plain) = piece();
        assert!(!serde_json::to_string(&plain)
            .unwrap()
            .contains("seam_allowances"));
    }

    #[test]
    fn round_trip_is_byte_stable() {
        let (_, p) = piece();
        let s = serde_json::to_string(&p).unwrap();
        let back: PatternPiece = serde_json::from_str(&s).unwrap();
        assert_eq!(back, p);
        assert_eq!(serde_json::to_string(&back).unwrap(), s);
    }
}
