//! Point-of-measure definitions and measurement service (P1-028; M2-100).
//!
//! A POM is defined semantically (piece code + anchor codes) and measured by
//! the Rust geometry engine, never by UI or AI code. Expected values and
//! tolerances are Pattern SME authority (SME-0004); Phase 1 POMs only measure.

use crate::authority::Authority;
use pattern_domain::{PatternPiece, PatternProject, ToleranceProfile};
use pattern_geometry::{loops::loop_curves, GeometryError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case", deny_unknown_fields)]
pub enum PomMethod {
    /// Straight-line distance between two anchors.
    AnchorDistance { from: String, to: String },
    /// Arc length along the sew perimeter, in traversal order, from one vertex anchor to another.
    PerimeterPath { from: String, to: String },
    /// Total sew-perimeter length.
    PerimeterLength,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PomDefinition {
    pub code: String,
    pub label: String,
    pub piece_code: String,
    pub method: PomMethod,
    /// Target value; SME-owned. `None` = measure only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_mm: Option<f64>,
    /// Acceptance tolerance; SME-owned. `None` = no acceptance check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance_mm: Option<f64>,
    pub authority: Authority,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PomError {
    #[error("POM {pom}: no unique piece with code '{piece}'")]
    Piece { pom: String, piece: String },
    #[error("POM {pom}: piece has no anchor '{anchor}'")]
    Anchor { pom: String, anchor: String },
    #[error("POM {pom}: anchor '{anchor}' is not a vertex of the sew perimeter")]
    NotOnPerimeter { pom: String, anchor: String },
    #[error("POM {pom}: {source}")]
    Geometry { pom: String, source: GeometryError },
    #[error("POM {pom}: expected value/tolerance require Pattern SME authority")]
    Authority { pom: String },
}

fn piece<'a>(p: &'a PatternProject, d: &PomDefinition) -> Result<&'a PatternPiece, PomError> {
    let mut it = p.pieces.iter().filter(|x| x.piece_code == d.piece_code);
    match (it.next(), it.next()) {
        (Some(x), None) => Ok(x),
        _ => Err(PomError::Piece {
            pom: d.code.clone(),
            piece: d.piece_code.clone(),
        }),
    }
}

fn anchor_id(
    pc: &PatternPiece,
    d: &PomDefinition,
    code: &str,
) -> Result<pattern_domain::AnchorId, PomError> {
    pc.anchors
        .iter()
        .find(|a| a.semantic_code.as_deref() == Some(code))
        .map(|a| a.anchor_id)
        .ok_or_else(|| PomError::Anchor {
            pom: d.code.clone(),
            anchor: code.into(),
        })
}

/// Measure one POM in millimetres.
pub fn measure(
    p: &PatternProject,
    d: &PomDefinition,
    tol: &ToleranceProfile,
) -> Result<f64, PomError> {
    if (d.expected_mm.is_some() || d.tolerance_mm.is_some())
        && d.authority != Authority::SmeApproved
    {
        return Err(PomError::Authority {
            pom: d.code.clone(),
        });
    }
    let pc = piece(p, d)?;
    let geo = |source| PomError::Geometry {
        pom: d.code.clone(),
        source,
    };
    match &d.method {
        PomMethod::AnchorDistance { from, to } => {
            let (a, b) = (anchor_id(pc, d, from)?, anchor_id(pc, d, to)?);
            let (pa, pb) = (
                pc.anchor(a).expect("found").position,
                pc.anchor(b).expect("found").position,
            );
            Ok(pa.distance(&pb).get())
        }
        PomMethod::PerimeterLength => {
            let mut s = 0.0;
            for (_, c) in loop_curves(pc, &pc.sew_perimeter).map_err(geo)? {
                s += c.length(tol).map_err(geo)?;
            }
            Ok(s)
        }
        PomMethod::PerimeterPath { from, to } => {
            let (a, b) = (anchor_id(pc, d, from)?, anchor_id(pc, d, to)?);
            let segs: Vec<_> = pc
                .sew_perimeter
                .segment_ids
                .iter()
                .map(|id| pc.segment(*id).expect("integrity checked"))
                .collect();
            let start = segs
                .iter()
                .position(|s| s.start_anchor == a)
                .ok_or_else(|| PomError::NotOnPerimeter {
                    pom: d.code.clone(),
                    anchor: from.clone(),
                })?;
            if !segs.iter().any(|s| s.start_anchor == b) {
                return Err(PomError::NotOnPerimeter {
                    pom: d.code.clone(),
                    anchor: to.clone(),
                });
            }
            let curves = loop_curves(pc, &pc.sew_perimeter).map_err(geo)?;
            let n = segs.len();
            let mut s = 0.0;
            for k in 0..n {
                let i = (start + k) % n;
                if segs[i].start_anchor == b && k > 0 {
                    break;
                }
                s += curves[i].1.length(tol).map_err(geo)?;
                if segs[i].end_anchor == b {
                    break;
                }
            }
            Ok(s)
        }
    }
}

/// Measure every POM; results keyed by code (deterministic order).
pub fn measure_all(
    p: &PatternProject,
    defs: &[PomDefinition],
    tol: &ToleranceProfile,
) -> Result<BTreeMap<String, f64>, PomError> {
    defs.iter()
        .map(|d| Ok((d.code.clone(), measure(p, d, tol)?)))
        .collect()
}

/// Synthetic Phase 1 POMs for the mock trouser — measure-only, no targets.
pub fn synthetic_poms() -> Vec<PomDefinition> {
    let d = |code: &str, piece: &str, method: PomMethod| PomDefinition {
        code: code.into(),
        label: format!("Synthetic {}", code.replace('_', " ")),
        piece_code: piece.into(),
        method,
        expected_mm: None,
        tolerance_mm: None,
        authority: Authority::Synthetic,
    };
    let dist = |f: &str, t: &str| PomMethod::AnchorDistance {
        from: f.into(),
        to: t.into(),
    };
    let path = |f: &str, t: &str| PomMethod::PerimeterPath {
        from: f.into(),
        to: t.into(),
    };
    let mut v = Vec::new();
    for pc in ["front", "back"] {
        v.push(d(
            &format!("synthetic_{pc}_waist_width"),
            pc,
            dist("waist_side", "waist_centre"),
        ));
        v.push(d(
            &format!("synthetic_{pc}_side_length"),
            pc,
            path("waist_side", "side_hem"),
        ));
        v.push(d(
            &format!("synthetic_{pc}_inseam_length"),
            pc,
            path("inseam_hem", "crotch_point"),
        ));
        v.push(d(
            &format!("synthetic_{pc}_hem_width"),
            pc,
            dist("side_hem", "inseam_hem"),
        ));
        v.push(d(
            &format!("synthetic_{pc}_perimeter"),
            pc,
            PomMethod::PerimeterLength,
        ));
    }
    v
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::synthetic::{mock_trouser_base, MOCK_FRONT};

    fn tol() -> ToleranceProfile {
        ToleranceProfile::synthetic_dev()
    }

    fn pt(code: &str) -> (f64, f64) {
        MOCK_FRONT
            .iter()
            .find(|(c, _, _)| *c == code)
            .map(|(_, x, y)| (*x, *y))
            .unwrap()
    }

    fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
        ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt()
    }

    #[test]
    fn measures_match_hand_computation() {
        let r = measure_all(&mock_trouser_base(), &synthetic_poms(), &tol()).unwrap();
        assert_eq!(r.len(), 10);
        assert_eq!(
            r["synthetic_front_waist_width"],
            dist(pt("waist_side"), pt("waist_centre"))
        );
        assert_eq!(r["synthetic_front_hem_width"], 220.0);
        let side = dist(pt("waist_side"), pt("side_hip"))
            + dist(pt("side_hip"), pt("side_knee"))
            + dist(pt("side_knee"), pt("side_hem"));
        assert!((r["synthetic_front_side_length"] - side).abs() < 1e-9);
        let inseam =
            dist(pt("inseam_hem"), pt("inseam_knee")) + dist(pt("inseam_knee"), pt("crotch_point"));
        assert!((r["synthetic_front_inseam_length"] - inseam).abs() < 1e-9);
        let perim: f64 = (0..MOCK_FRONT.len())
            .map(|i| {
                let (a, b) = (MOCK_FRONT[i], MOCK_FRONT[(i + 1) % MOCK_FRONT.len()]);
                dist((a.1, a.2), (b.1, b.2))
            })
            .sum();
        assert!((r["synthetic_front_perimeter"] - perim).abs() < 1e-9);
    }

    #[test]
    fn errors_are_typed() {
        let p = mock_trouser_base();
        let mut d = synthetic_poms()[0].clone();
        d.piece_code = "sleeve".into();
        assert!(matches!(
            measure(&p, &d, &tol()),
            Err(PomError::Piece { .. })
        ));
        let mut d = synthetic_poms()[0].clone();
        d.method = PomMethod::AnchorDistance {
            from: "waist_side".into(),
            to: "nowhere".into(),
        };
        assert!(matches!(
            measure(&p, &d, &tol()),
            Err(PomError::Anchor { .. })
        ));
    }

    #[test]
    fn targets_require_sme_authority() {
        let mut d = synthetic_poms()[0].clone();
        d.expected_mm = Some(250.0);
        d.tolerance_mm = Some(3.0);
        assert!(matches!(
            measure(&mock_trouser_base(), &d, &tol()),
            Err(PomError::Authority { .. })
        ));
    }

    #[test]
    fn round_trips() {
        let v = synthetic_poms();
        let back: Vec<PomDefinition> =
            serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap();
        assert_eq!(back, v);
    }
}
