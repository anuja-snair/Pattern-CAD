//! Seam pairs and seam walking (P1-051; M1-040 "seam-pair length mismatch and
//! unmatched notch diagnostics", M2-100 seam-pair measures).
//!
//! A seam side is a perimeter path between two semantic anchors on one piece.
//! Definitions and acceptance tolerances are Pattern SME authority (SME-0001,
//! SME-0007): code measures and reports; it does not decide what is acceptable
//! unless an SME-approved tolerance exists.

use crate::authority::Authority;
use crate::pom::{measure, PomDefinition, PomError, PomMethod};
use pattern_domain::{AnchorRef, FeatureKind, PatternProject, SegmentId, ToleranceProfile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeamSide {
    pub piece_code: String,
    /// Path start anchor semantic code (perimeter traversal order).
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeamPairDefinition {
    pub code: String,
    pub label: String,
    pub a: SeamSide,
    pub b: SeamSide,
    /// Maximum |length(a) − length(b)|; SME-owned. `None` = report only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance_mm: Option<f64>,
    pub authority: Authority,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeamSideMeasure {
    pub length_mm: f64,
    pub notches: usize,
    pub segment_ids: Vec<String>,
}

fn side_def(code: &str, s: &SeamSide) -> PomDefinition {
    PomDefinition {
        code: code.into(),
        label: code.into(),
        piece_code: s.piece_code.clone(),
        method: PomMethod::PerimeterPath {
            from: s.from.clone(),
            to: s.to.clone(),
        },
        expected_mm: None,
        tolerance_mm: None,
        authority: Authority::Synthetic,
    }
}

/// Length (via the POM service) and notches along one seam side.
pub fn measure_side(
    p: &PatternProject,
    pair_code: &str,
    s: &SeamSide,
    tol: &ToleranceProfile,
) -> Result<SeamSideMeasure, PomError> {
    let length_mm = measure(p, &side_def(pair_code, s), tol)?;
    // The POM service validated piece and anchors; walk the same path for notches.
    let pc = p
        .pieces
        .iter()
        .find(|x| x.piece_code == s.piece_code)
        .expect("validated by measure");
    let id = |code: &str| {
        pc.anchors
            .iter()
            .find(|a| a.semantic_code.as_deref() == Some(code))
            .map(|a| a.anchor_id)
            .expect("validated")
    };
    let (a, b) = (id(&s.from), id(&s.to));
    let segs: Vec<_> = pc
        .sew_perimeter
        .segment_ids
        .iter()
        .filter_map(|i| pc.segment(*i))
        .collect();
    let start = segs
        .iter()
        .position(|x| x.start_anchor == a)
        .expect("validated");
    let mut path: Vec<SegmentId> = vec![];
    let mut anchors = BTreeSet::new();
    for k in 0..segs.len() {
        let x = segs[(start + k) % segs.len()];
        if x.start_anchor == b && k > 0 {
            break;
        }
        path.push(x.segment_id);
        anchors.insert(x.start_anchor);
        anchors.insert(x.end_anchor);
        if x.end_anchor == b {
            break;
        }
    }
    let notches = pc
        .features
        .iter()
        .filter(|f| f.kind == FeatureKind::Notch)
        .filter(|f| match &f.anchor {
            AnchorRef::Anchor { anchor_id } => anchors.contains(anchor_id),
            AnchorRef::SegmentParameter { segment_id, .. } => path.contains(segment_id),
        })
        .count();
    Ok(SeamSideMeasure {
        length_mm,
        notches,
        segment_ids: path.iter().map(ToString::to_string).collect(),
    })
}

/// Synthetic Phase 1 seam pairs for the mock trouser (report-only, no tolerance).
pub fn synthetic_seam_pairs() -> Vec<SeamPairDefinition> {
    let side = |pc: &str, f: &str, t: &str| SeamSide {
        piece_code: pc.into(),
        from: f.into(),
        to: t.into(),
    };
    vec![
        SeamPairDefinition {
            code: "synthetic_outseam".into(),
            label: "Synthetic outseam (front ↔ back)".into(),
            a: side("front", "waist_side", "side_hem"),
            b: side("back", "waist_side", "side_hem"),
            tolerance_mm: None,
            authority: Authority::Synthetic,
        },
        SeamPairDefinition {
            code: "synthetic_inseam".into(),
            label: "Synthetic inseam (front ↔ back)".into(),
            a: side("front", "inseam_hem", "crotch_point"),
            b: side("back", "inseam_hem", "crotch_point"),
            tolerance_mm: None,
            authority: Authority::Synthetic,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthetic::mock_trouser_base;

    #[test]
    fn walks_synthetic_seams() {
        let p = mock_trouser_base();
        let tol = ToleranceProfile::synthetic_dev();
        for d in synthetic_seam_pairs() {
            let a = measure_side(&p, &d.code, &d.a, &tol).unwrap();
            let b = measure_side(&p, &d.code, &d.b, &tol).unwrap();
            assert!(a.length_mm > 0.0 && b.length_mm > 0.0 && !a.segment_ids.is_empty());
            // Each mock side seam carries its knee notch.
            assert_eq!((a.notches, b.notches), (1, 1), "{}", d.code);
        }
    }

    #[test]
    fn unknown_anchor_is_a_typed_error() {
        let p = mock_trouser_base();
        let s = SeamSide {
            piece_code: "front".into(),
            from: "nope".into(),
            to: "side_hem".into(),
        };
        assert!(matches!(
            measure_side(&p, "x", &s, &ToleranceProfile::synthetic_dev()),
            Err(PomError::Anchor { .. })
        ));
    }
}
