//! Offsets: curves at a fixed distance (sewing line ⇄ cutting line) and the
//! derived cutting-line polygon of a piece with seam allowances (ADR-0003).
//!
//! Only `+ - * / sqrt` on persisted paths; accuracy bounded by the profile's
//! `flattening_deviation_mm`.

use crate::curve::Curve;
use crate::error::GeometryError;
use crate::loops::{loop_curves, polygon_signed_area};
use crate::vec2::V2;
use pattern_domain::{Orientation, PatternPiece, ToleranceProfile};

/// Maximum recursive subdivisions when fitting a cubic offset.
pub const MAX_OFFSET_DEPTH: u32 = 10;
/// Interior samples used to measure offset error per fitted cubic.
const ERROR_SAMPLES: u32 = 8;
/// Convex corners whose miter would reach further than this multiple of the
/// allowance are bevelled (two points) instead of mitred.
pub const MITER_LIMIT: f64 = 4.0;
/// Largest cut-line polygon checked for self-intersection (O(n²) check).
pub const MAX_CUT_POINTS: usize = 6_000;

fn unit(v: V2, tol: &ToleranceProfile) -> Option<V2> {
    let n = v.norm();
    (n.is_finite() && !tol.is_degenerate_length(n)).then(|| v * (1.0 / n))
}

/// Intersection of the infinite lines (p, p + u) and (q, q + w); `None` if parallel.
pub fn line_intersection(p: V2, u: V2, q: V2, w: V2, tol: &ToleranceProfile) -> Option<V2> {
    let den = u.cross(w);
    let (un, wn) = (u.norm(), w.norm());
    if !(un > 0.0 && wn > 0.0) || (den / (un * wn)).abs() <= tol.angle_epsilon_rad {
        return None;
    }
    let t = (q - p).cross(w) / den;
    Some(p + u * t)
}

fn end_tangents(c: &Curve, tol: &ToleranceProfile) -> Result<(V2, V2), GeometryError> {
    Ok((c.tangent(0.0, tol)?, c.tangent(1.0, tol)?))
}

/// Offset of one curve by `d` mm to the **left** of its direction of travel
/// (negative `d` = right). Lines are exact; cubics are fitted (Tiller–Hanson)
/// and subdivided until every sample is within `flattening_deviation_mm` of
/// the true offset. Returns `(curves, max_error_mm)`.
pub fn offset_curve(
    c: &Curve,
    d: f64,
    tol: &ToleranceProfile,
) -> Result<(Vec<Curve>, f64), GeometryError> {
    if !d.is_finite() {
        return Err(GeometryError::NonFinite);
    }
    if d == 0.0 {
        return Ok((vec![*c], 0.0));
    }
    let mut out = Vec::new();
    let mut max_err = 0.0_f64;
    offset_into(c, d, tol, 0, &mut out, &mut max_err)?;
    Ok((out, max_err))
}

fn offset_into(
    c: &Curve,
    d: f64,
    tol: &ToleranceProfile,
    depth: u32,
    out: &mut Vec<Curve>,
    max_err: &mut f64,
) -> Result<(), GeometryError> {
    let (t0, t1) = end_tangents(c, tol)?;
    match c {
        Curve::Line([a, b]) => {
            let n = t0.perp() * d;
            out.push(Curve::Line([*a + n, *b + n]));
            Ok(())
        }
        Curve::Cubic([p0, p1, p2, p3]) => {
            let q0 = *p0 + t0.perp() * d;
            let q3 = *p3 + t1.perp() * d;
            // Middle control-polygon leg, offset; fall back to the end tangents.
            let mid = unit(*p2 - *p1, tol);
            let (q1, q2) = match mid {
                Some(m) => {
                    let mo = *p1 + m.perp() * d;
                    let q1 = line_intersection(q0, t0, mo, m, tol).unwrap_or(*p1 + t0.perp() * d);
                    let q2 = line_intersection(q3, t1, mo, m, tol).unwrap_or(*p2 + t1.perp() * d);
                    (q1, q2)
                }
                None => (*p1 + t0.perp() * d, *p2 + t1.perp() * d),
            };
            let cand = Curve::Cubic([q0, q1, q2, q3]);
            let mut err = 0.0_f64;
            for i in 1..ERROR_SAMPLES {
                let t = f64::from(i) / f64::from(ERROR_SAMPLES);
                let q = cand.eval(t)?;
                let (_, dist) = c.nearest(q, tol)?;
                err = err.max((dist - d.abs()).abs());
            }
            if err <= tol.flattening_deviation_mm || depth >= MAX_OFFSET_DEPTH {
                *max_err = max_err.max(err);
                out.push(cand);
                return Ok(());
            }
            let (l, r) = c.split(0.5)?;
            offset_into(&l, d, tol, depth + 1, out, max_err)?;
            offset_into(&r, d, tol, depth + 1, out, max_err)
        }
    }
}

/// Samples per curve when searching for curve–curve intersections.
const INTERSECT_SAMPLES: u32 = 128;

fn sampled(c: &Curve) -> Result<Vec<(f64, V2)>, GeometryError> {
    (0..=INTERSECT_SAMPLES)
        .map(|i| {
            let t = f64::from(i) / f64::from(INTERSECT_SAMPLES);
            Ok((t, c.eval(t)?))
        })
        .collect()
}

/// Proper crossing of two curves, found on sampled polylines: returns the
/// crossing with the largest parameter on `a` (nearest `a`'s end) as
/// `(t_a, t_b, point)`. Parameters are interpolated within a sample interval.
pub fn curve_crossing(a: &Curve, b: &Curve) -> Result<Option<(f64, f64, V2)>, GeometryError> {
    if !a.bbox().overlaps(&b.bbox(), 0.0) {
        return Ok(None);
    }
    let (pa, pb) = (sampled(a)?, sampled(b)?);
    let mut best: Option<(f64, f64, V2)> = None;
    for i in (0..pa.len() - 1).rev() {
        let (ta0, a0) = pa[i];
        let (ta1, a1) = pa[i + 1];
        let r = a1 - a0;
        for j in 0..pb.len() - 1 {
            let (tb0, b0) = pb[j];
            let (tb1, b1) = pb[j + 1];
            let s = b1 - b0;
            let den = r.cross(s);
            if den == 0.0 {
                continue;
            }
            let u = (b0 - a0).cross(s) / den;
            let v = (b0 - a0).cross(r) / den;
            if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                let ta = ta0 + (ta1 - ta0) * u;
                if best.is_none_or(|bst| ta > bst.0) {
                    best = Some((ta, tb0 + (tb1 - tb0) * v, a0 + r * u));
                }
            }
        }
        if best.is_some() {
            break;
        }
    }
    Ok(best)
}

/// Outward unit normal direction sign: for a counter-clockwise loop the
/// interior is on the left, so "outward" is to the right (negative left offset).
pub fn outward_sign(o: Orientation) -> f64 {
    match o {
        Orientation::CounterClockwise => -1.0,
        Orientation::Clockwise => 1.0,
    }
}

/// Derived cutting line: the sew perimeter flattened and offset outward by each
/// segment's seam allowance, joined with mitres (bevel beyond [`MITER_LIMIT`]).
/// `None` when the piece defines no seam allowances.
pub fn cut_line(
    piece: &PatternPiece,
    tol: &ToleranceProfile,
) -> Result<Option<Vec<V2>>, GeometryError> {
    if piece.seam_allowances.is_empty() {
        return Ok(None);
    }
    let s = outward_sign(piece.sew_perimeter.orientation);
    // Flattened edges of the whole loop with their widths.
    let mut edges: Vec<(V2, V2, f64)> = Vec::new();
    for (sid, c) in loop_curves(piece, &piece.sew_perimeter)? {
        let w = piece
            .seam_allowance(sid)
            .ok_or(GeometryError::MissingSegment(sid))?;
        let pts = c.flatten(tol);
        for pair in pts.windows(2) {
            if !tol.is_degenerate_length((pair[1] - pair[0]).norm()) {
                edges.push((pair[0], pair[1], w));
            }
        }
    }
    if edges.len() < 3 {
        return Err(GeometryError::ZeroArea);
    }
    let off: Vec<(V2, V2, V2)> = edges
        .iter()
        .map(|(a, b, w)| {
            let u = unit(*b - *a, tol).ok_or(GeometryError::NonFinite)?;
            let n = u.perp() * (s * w);
            Ok((*a + n, *b + n, u))
        })
        .collect::<Result<_, GeometryError>>()?;
    let n = off.len();
    let mut out = Vec::with_capacity(n + 8);
    for i in 0..n {
        let (prev, cur) = (&off[(i + n - 1) % n], &off[i]);
        let (wp, wc) = (edges[(i + n - 1) % n].2, edges[i].2);
        let vertex = edges[i].0;
        match line_intersection(prev.0, prev.2, cur.0, cur.2, tol) {
            Some(x)
                if (x - vertex).norm() <= MITER_LIMIT * wp.max(wc) + tol.point_coincidence_mm =>
            {
                out.push(x)
            }
            Some(_) => {
                out.push(prev.1);
                out.push(cur.0);
            }
            None => {
                if (prev.1 - cur.0).norm() <= tol.point_coincidence_mm {
                    out.push((prev.1 + cur.0) * 0.5);
                } else {
                    out.push(prev.1);
                    out.push(cur.0);
                }
            }
        }
    }
    for p in &out {
        if !p.is_finite()
            || p.x.abs() > tol.max_abs_coordinate_mm
            || p.y.abs() > tol.max_abs_coordinate_mm
        {
            return Err(GeometryError::CoordinateBudgetExceeded);
        }
    }
    Ok(Some(out))
}

fn segments_cross(a: V2, b: V2, c: V2, d: V2) -> bool {
    let o = |p: V2, q: V2, r: V2| (q - p).cross(r - p);
    let (d1, d2, d3, d4) = (o(c, d, a), o(c, d, b), o(a, b, c), o(a, b, d));
    ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
}

/// True if the closed polygon has two non-adjacent edges that properly cross.
pub fn polygon_self_intersects(pts: &[V2]) -> Result<bool, GeometryError> {
    let n = pts.len();
    if n > MAX_CUT_POINTS {
        return Err(GeometryError::BudgetExceeded("cut line points"));
    }
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            if segments_cross(a, b, pts[j], pts[(j + 1) % n]) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Area enclosed by a closed polygon (mm², absolute).
pub fn polygon_area(pts: &[V2]) -> f64 {
    polygon_signed_area(pts).abs()
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    fn tol() -> ToleranceProfile {
        ToleranceProfile::synthetic_dev()
    }

    #[test]
    fn line_offset_is_exact_and_left_positive() {
        let c = Curve::Line([V2::new(0.0, 0.0), V2::new(100.0, 0.0)]);
        let (o, err) = offset_curve(&c, 10.0, &tol()).unwrap();
        assert_eq!(
            o,
            vec![Curve::Line([V2::new(0.0, 10.0), V2::new(100.0, 10.0)])]
        );
        assert_eq!(err, 0.0);
        let (o, _) = offset_curve(&c, -10.0, &tol()).unwrap();
        assert_eq!(o[0].start(), V2::new(0.0, -10.0));
    }

    #[test]
    fn cubic_offset_is_within_flattening_tolerance() {
        let c = Curve::Cubic([
            V2::new(0.0, 0.0),
            V2::new(50.0, 120.0),
            V2::new(150.0, -80.0),
            V2::new(200.0, 40.0),
        ]);
        for d in [10.0, -10.0, 25.0] {
            let (parts, err) = offset_curve(&c, d, &tol()).unwrap();
            assert!(err <= tol().flattening_deviation_mm, "{err}");
            assert!(parts.len() > 1);
            // Pieces join end to start.
            for w in parts.windows(2) {
                assert!((w[0].end() - w[1].start()).norm() < 1e-9);
            }
            // Independent check at 64 samples per piece.
            for p in &parts {
                for i in 0..=64 {
                    let q = p.eval(f64::from(i) / 64.0).unwrap();
                    let (_, dist) = c.nearest(q, &tol()).unwrap();
                    assert!((dist - d.abs()).abs() < 0.05, "d={d} dist={dist}");
                }
            }
        }
    }

    #[test]
    fn polygon_self_intersection() {
        let sq = [
            V2::new(0.0, 0.0),
            V2::new(10.0, 0.0),
            V2::new(10.0, 10.0),
            V2::new(0.0, 10.0),
        ];
        assert!(!polygon_self_intersects(&sq).unwrap());
        let bow = [
            V2::new(0.0, 0.0),
            V2::new(10.0, 10.0),
            V2::new(10.0, 0.0),
            V2::new(0.0, 10.0),
        ];
        assert!(polygon_self_intersects(&bow).unwrap());
        assert!(polygon_self_intersects(&vec![V2::new(0.0, 0.0); MAX_CUT_POINTS + 1]).is_err());
    }
}
