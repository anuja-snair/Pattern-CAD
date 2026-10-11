//! Curve-chain and closed-loop validation (P1-014).
//!
//! Checks a piece's sew perimeter against a tolerance profile and reports
//! *all* findings (not just the first) so operators see every problem:
//! anchor resolution, coordinate budget, degenerate segments, closure gaps,
//! zero area, declared-vs-actual orientation and self-intersection.
//!
//! Self-intersection is tested on deterministic flattenings (deviation ≤
//! `flattening_deviation_mm`) with a bounded edge budget.

use crate::curve::{BoundingBox, Curve};
use crate::error::GeometryError;
use crate::vec2::V2;
use pattern_domain::{CurveLoop, Orientation, PatternPiece, SegmentId, ToleranceProfile};

/// Maximum flattened edges examined per loop (hostile-input budget).
pub const MAX_LOOP_EDGES: usize = 50_000;

/// Resolve the loop's segments to curves in traversal order.
pub fn loop_curves(
    piece: &PatternPiece,
    l: &CurveLoop,
) -> Result<Vec<(SegmentId, Curve)>, GeometryError> {
    l.segment_ids
        .iter()
        .map(|id| {
            let seg = piece
                .segment(*id)
                .ok_or(GeometryError::MissingSegment(*id))?;
            Ok((*id, Curve::from_segment(piece, seg)?))
        })
        .collect()
}

/// Shoelace area of a closed polyline (positive = counter-clockwise, y up).
pub fn polygon_signed_area(points: &[V2]) -> f64 {
    let n = points.len();
    let mut twice = 0.0;
    for i in 0..n {
        twice += points[i].cross(points[(i + 1) % n]);
    }
    twice * 0.5
}

/// Flattened closed polygon of the loop (without repeating the first point).
pub fn flatten_loop(curves: &[(SegmentId, Curve)], tol: &ToleranceProfile) -> Vec<V2> {
    let mut pts = Vec::new();
    for (_, c) in curves {
        let poly = c.flatten(tol);
        pts.extend_from_slice(&poly[..poly.len() - 1]);
    }
    pts
}

/// Signed enclosed area (mm²) of the flattened loop.
pub fn loop_signed_area(
    piece: &PatternPiece,
    l: &CurveLoop,
    tol: &ToleranceProfile,
) -> Result<f64, GeometryError> {
    Ok(polygon_signed_area(&flatten_loop(
        &loop_curves(piece, l)?,
        tol,
    )))
}

/// Total arc length (mm) of the loop.
pub fn loop_length(
    piece: &PatternPiece,
    l: &CurveLoop,
    tol: &ToleranceProfile,
) -> Result<f64, GeometryError> {
    let mut s = 0.0;
    for (_, c) in loop_curves(piece, l)? {
        s += c.length(tol)?;
    }
    Ok(s)
}

#[derive(Clone, Copy)]
struct Edge {
    seg: usize,
    a: V2,
    b: V2,
}

/// Do closed segments `p1p2` and `q1q2` touch or cross within `eps`?
fn edges_meet(p1: V2, p2: V2, q1: V2, q2: V2, eps: f64) -> bool {
    let r = p2 - p1;
    let s = q2 - q1;
    let denom = r.cross(s);
    let qp = q1 - p1;
    let rr = r.dot(r);
    let ss = s.dot(s);
    if denom.abs() > eps * (rr.sqrt() + ss.sqrt()) {
        let t = qp.cross(s) / denom;
        let u = qp.cross(r) / denom;
        let et = if rr > 0.0 { eps / rr.sqrt() } else { 0.0 };
        let eu = if ss > 0.0 { eps / ss.sqrt() } else { 0.0 };
        return t >= -et && t <= 1.0 + et && u >= -eu && u <= 1.0 + eu;
    }
    // Parallel: meet only if collinear (within eps) and overlapping.
    let dist = |p: V2, a: V2, b: V2| crate::curve::Curve::Line([a, b]).nearest_unchecked(p);
    dist(q1, p1, p2) <= eps
        || dist(q2, p1, p2) <= eps
        || dist(p1, q1, q2) <= eps
        || dist(p2, q1, q2) <= eps
}

impl Curve {
    /// Distance from `p` to a line curve without tolerance plumbing (internal).
    pub(crate) fn nearest_unchecked(&self, p: V2) -> f64 {
        if let Curve::Line([a, b]) = self {
            let ab = *b - *a;
            let len2 = ab.dot(ab);
            let t = if len2 > 0.0 {
                ((p - *a).dot(ab) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (a.lerp(*b, t) - p).norm()
        } else {
            f64::INFINITY
        }
    }
}

/// Validate a closed loop. Returns every finding; an empty vector means valid.
pub fn validate_loop(
    piece: &PatternPiece,
    l: &CurveLoop,
    tol: &ToleranceProfile,
) -> Vec<GeometryError> {
    let mut out = Vec::new();
    let curves = match loop_curves(piece, l) {
        Ok(c) => c,
        Err(e) => return vec![e],
    };
    let n = curves.len();

    // Coordinate budget (anchors and control points).
    if curves.iter().any(|(_, c)| {
        c.control_points().iter().any(|p| {
            !p.is_finite()
                || p.x.abs() > tol.max_abs_coordinate_mm
                || p.y.abs() > tol.max_abs_coordinate_mm
        })
    }) {
        out.push(GeometryError::CoordinateBudgetExceeded);
        return out;
    }

    // Degenerate segments.
    for (id, c) in &curves {
        match c.length(tol) {
            Ok(len) if tol.is_degenerate_length(len) => {
                out.push(GeometryError::DegenerateCurve(*id))
            }
            Ok(_) => {}
            Err(e) => out.push(e),
        }
    }

    // Closure (geometric, in addition to the topological check in the domain).
    for i in 0..n {
        let (id, c) = &curves[i];
        let next = &curves[(i + 1) % n].1;
        let gap = (next.start() - c.end()).norm();
        if gap > tol.loop_closure_mm {
            out.push(GeometryError::LoopNotClosed {
                after: *id,
                gap_mm: gap,
            });
        }
    }

    // Flatten once; build edges tagged with their segment index.
    let mut edges: Vec<Edge> = Vec::new();
    let mut boxes: Vec<BoundingBox> = Vec::with_capacity(n);
    for (i, (_, c)) in curves.iter().enumerate() {
        let poly = c.flatten(tol);
        boxes.push(c.bbox());
        for w in poly.windows(2) {
            edges.push(Edge {
                seg: i,
                a: w[0],
                b: w[1],
            });
        }
        if edges.len() > MAX_LOOP_EDGES {
            out.push(GeometryError::BudgetExceeded("loop edges"));
            return out;
        }
    }

    // Area and orientation.
    let poly: Vec<V2> = edges.iter().map(|e| e.a).collect();
    let area = polygon_signed_area(&poly);
    if area.abs() <= tol.min_segment_length_mm * tol.min_segment_length_mm {
        out.push(GeometryError::ZeroArea);
    } else {
        let found = if area > 0.0 {
            Orientation::CounterClockwise
        } else {
            Orientation::Clockwise
        };
        if found != l.orientation {
            out.push(GeometryError::OrientationMismatch {
                declared: l.orientation,
                found,
            });
        }
    }

    // Self-intersection: any two non-adjacent edges meeting. Edges adjacent in
    // traversal order legitimately share one vertex.
    let m = edges.len();
    let eps = tol.point_coincidence_mm;
    let mut reported = std::collections::BTreeSet::new();
    for i in 0..m {
        for j in (i + 1)..m {
            let adjacent = j == i + 1 || (i == 0 && j == m - 1);
            if adjacent {
                continue;
            }
            let (ei, ej) = (edges[i], edges[j]);
            if !boxes[ei.seg].overlaps(&boxes[ej.seg], eps) {
                continue;
            }
            if edges_meet(ei.a, ei.b, ej.a, ej.b, eps) {
                let (a, b) = (curves[ei.seg].0, curves[ej.seg].0);
                let key = if a <= b { (a, b) } else { (b, a) };
                if reported.insert(key) {
                    out.push(GeometryError::SelfIntersection { a: key.0, b: key.1 });
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pattern_domain::synthetic::Fx;
    use pattern_domain::{MaterialId, Point2, SegmentGeometry};

    fn tol() -> ToleranceProfile {
        ToleranceProfile::synthetic_dev()
    }

    fn piece() -> PatternPiece {
        let mut fx = Fx::new("loops");
        let m = MaterialId::generate(&mut fx.ids);
        fx.piece("front", m, 0.0)
    }

    fn code_anchor(p: &mut PatternPiece, code: &str) -> pattern_domain::AnchorId {
        p.anchors
            .iter()
            .find(|a| a.semantic_code.as_deref() == Some(code))
            .unwrap()
            .anchor_id
    }

    #[test]
    fn synthetic_piece_loop_is_valid() {
        let p = piece();
        assert_eq!(validate_loop(&p, &p.sew_perimeter, &tol()), vec![]);
        let area = loop_signed_area(&p, &p.sew_perimeter, &tol()).unwrap();
        assert!(area > 300_000.0, "ccw area positive, got {area}");
        assert!(loop_length(&p, &p.sew_perimeter, &tol()).unwrap() > 2600.0);
    }

    #[test]
    fn detects_self_intersection_bow_tie() {
        let mut p = piece();
        // Swap two corners' positions: the quadrilateral becomes a bow-tie.
        let b = code_anchor(&mut p, "corner_b");
        let c = code_anchor(&mut p, "corner_c");
        let pb = p.anchor(b).unwrap().position;
        let pc = p.anchor(c).unwrap().position;
        p.anchor_mut(b).unwrap().position = pc;
        p.anchor_mut(c).unwrap().position = pb;
        let f = validate_loop(&p, &p.sew_perimeter, &tol());
        assert!(
            f.iter()
                .any(|e| matches!(e, GeometryError::SelfIntersection { .. })),
            "{f:?}"
        );
    }

    #[test]
    fn detects_curve_crossing_an_edge() {
        let mut p = piece();
        // Pull the cubic's controls far below the bottom edge so it crosses it.
        let cubic = p
            .segments
            .iter()
            .find(|s| matches!(s.geometry, SegmentGeometry::CubicBezier { .. }))
            .unwrap()
            .segment_id;
        p.segment_mut(cubic).unwrap().geometry = SegmentGeometry::CubicBezier {
            control_1: Point2::new(250.0, -900.0).unwrap(),
            control_2: Point2::new(50.0, -900.0).unwrap(),
        };
        let f = validate_loop(&p, &p.sew_perimeter, &tol());
        assert!(
            f.iter()
                .any(|e| matches!(e, GeometryError::SelfIntersection { .. })),
            "{f:?}"
        );
    }

    #[test]
    fn detects_orientation_mismatch() {
        let mut p = piece();
        p.sew_perimeter.orientation = Orientation::Clockwise;
        assert_eq!(
            validate_loop(&p, &p.sew_perimeter, &tol()),
            vec![GeometryError::OrientationMismatch {
                declared: Orientation::Clockwise,
                found: Orientation::CounterClockwise
            }]
        );
    }

    #[test]
    fn detects_degenerate_segment_and_zero_area() {
        let mut p = piece();
        let a = code_anchor(&mut p, "corner_a");
        let b = code_anchor(&mut p, "corner_b");
        let pa = p.anchor(a).unwrap().position;
        p.anchor_mut(b).unwrap().position = pa;
        let f = validate_loop(&p, &p.sew_perimeter, &tol());
        assert!(
            f.iter()
                .any(|e| matches!(e, GeometryError::DegenerateCurve(_))),
            "{f:?}"
        );

        let mut flat = piece();
        for a in flat.anchors.iter_mut() {
            a.position = Point2::new(a.position.x(), 0.0).unwrap();
        }
        let cubic = flat
            .segments
            .iter()
            .find(|s| matches!(s.geometry, SegmentGeometry::CubicBezier { .. }))
            .unwrap()
            .segment_id;
        flat.segment_mut(cubic).unwrap().geometry = SegmentGeometry::Line;
        let f = validate_loop(&flat, &flat.sew_perimeter, &tol());
        assert!(f.contains(&GeometryError::ZeroArea), "{f:?}");
    }

    #[test]
    fn detects_missing_anchor_and_budget() {
        let mut p = piece();
        let a = code_anchor(&mut p, "corner_a");
        p.anchors.retain(|x| x.anchor_id != a);
        assert_eq!(
            validate_loop(&p, &p.sew_perimeter, &tol()),
            vec![GeometryError::AnchorInvalidated(a)]
        );

        let mut p = piece();
        p.anchors[0].position = Point2::new(1.0e9, 0.0).unwrap();
        assert_eq!(
            validate_loop(&p, &p.sew_perimeter, &tol()),
            vec![GeometryError::CoordinateBudgetExceeded]
        );
    }

    #[test]
    fn touching_non_adjacent_vertex_counts_as_intersection() {
        let mut p = piece();
        // Move corner_d onto the bottom edge A–B (touching, not crossing).
        let d = code_anchor(&mut p, "corner_d");
        let cubic = p
            .segments
            .iter()
            .find(|s| matches!(s.geometry, SegmentGeometry::CubicBezier { .. }))
            .unwrap()
            .segment_id;
        p.segment_mut(cubic).unwrap().geometry = SegmentGeometry::Line;
        p.anchor_mut(d).unwrap().position = Point2::new(150.0, 0.0).unwrap();
        let f = validate_loop(&p, &p.sew_perimeter, &tol());
        assert!(
            f.iter()
                .any(|e| matches!(e, GeometryError::SelfIntersection { .. })),
            "{f:?}"
        );
    }

    #[test]
    fn edges_meet_cases() {
        let e = tol().point_coincidence_mm;
        let v = V2::new;
        assert!(edges_meet(
            v(0.0, 0.0),
            v(10.0, 10.0),
            v(0.0, 10.0),
            v(10.0, 0.0),
            e
        ));
        assert!(!edges_meet(
            v(0.0, 0.0),
            v(10.0, 0.0),
            v(0.0, 1.0),
            v(10.0, 1.0),
            e
        ));
        assert!(edges_meet(
            v(0.0, 0.0),
            v(10.0, 0.0),
            v(5.0, 0.0),
            v(15.0, 0.0),
            e
        ));
        assert!(!edges_meet(
            v(0.0, 0.0),
            v(10.0, 0.0),
            v(11.0, 0.0),
            v(15.0, 0.0),
            e
        ));
        assert!(edges_meet(
            v(0.0, 0.0),
            v(10.0, 0.0),
            v(5.0, 0.0),
            v(5.0, 5.0),
            e
        ));
    }
}
