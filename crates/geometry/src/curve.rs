//! Line and cubic Bézier primitives (P1-013).

use crate::error::GeometryError;
use crate::vec2::V2;
use pattern_domain::{CurveSegment, PatternPiece, SegmentGeometry, ToleranceProfile};

/// Bounded recursion depth for adaptive algorithms (resource budget).
const MAX_DEPTH: u32 = 18;

/// 5-point Gauss–Legendre abscissae/weights on [-1, 1].
const GL_X: [f64; 5] = [
    0.0,
    0.538_469_310_105_683_1,
    -0.538_469_310_105_683_1,
    0.906_179_845_938_664,
    -0.906_179_845_938_664,
];
const GL_W: [f64; 5] = [
    0.568_888_888_888_888_9,
    0.478_628_670_499_366_5,
    0.478_628_670_499_366_5,
    0.236_926_885_056_189_08,
    0.236_926_885_056_189_08,
];

/// Axis-aligned bounding box in millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub min: V2,
    pub max: V2,
}

impl BoundingBox {
    pub fn from_point(p: V2) -> Self {
        Self { min: p, max: p }
    }

    pub fn include(&mut self, p: V2) {
        self.min = V2::new(self.min.x.min(p.x), self.min.y.min(p.y));
        self.max = V2::new(self.max.x.max(p.x), self.max.y.max(p.y));
    }

    pub fn union(mut self, o: BoundingBox) -> Self {
        self.include(o.min);
        self.include(o.max);
        self
    }

    pub fn contains(&self, p: V2, slack: f64) -> bool {
        p.x >= self.min.x - slack
            && p.x <= self.max.x + slack
            && p.y >= self.min.y - slack
            && p.y <= self.max.y + slack
    }

    pub fn overlaps(&self, o: &BoundingBox, slack: f64) -> bool {
        self.min.x <= o.max.x + slack
            && o.min.x <= self.max.x + slack
            && self.min.y <= o.max.y + slack
            && o.min.y <= self.max.y + slack
    }
}

/// Computational curve form of a CGDM segment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Curve {
    Line([V2; 2]),
    Cubic([V2; 4]),
}

fn check_t(t: f64) -> Result<(), GeometryError> {
    if t.is_finite() && (0.0..=1.0).contains(&t) {
        Ok(())
    } else {
        Err(GeometryError::ParameterOutOfRange(t))
    }
}

impl Curve {
    /// Build from a segment, resolving its anchors in `piece`.
    pub fn from_segment(piece: &PatternPiece, seg: &CurveSegment) -> Result<Curve, GeometryError> {
        let start = piece
            .anchor(seg.start_anchor)
            .ok_or(GeometryError::AnchorInvalidated(seg.start_anchor))?;
        let end = piece
            .anchor(seg.end_anchor)
            .ok_or(GeometryError::AnchorInvalidated(seg.end_anchor))?;
        let (p0, p3) = (V2::from(start.position), V2::from(end.position));
        Ok(match seg.geometry {
            SegmentGeometry::Line => Curve::Line([p0, p3]),
            SegmentGeometry::CubicBezier {
                control_1,
                control_2,
            } => Curve::Cubic([p0, V2::from(control_1), V2::from(control_2), p3]),
        })
    }

    pub fn start(&self) -> V2 {
        match self {
            Curve::Line(p) => p[0],
            Curve::Cubic(p) => p[0],
        }
    }

    pub fn end(&self) -> V2 {
        match self {
            Curve::Line(p) => p[1],
            Curve::Cubic(p) => p[3],
        }
    }

    /// Control polygon (endpoints for a line).
    pub fn control_points(&self) -> &[V2] {
        match self {
            Curve::Line(p) => p,
            Curve::Cubic(p) => p,
        }
    }

    pub(crate) fn point_unchecked(&self, t: f64) -> V2 {
        match self {
            Curve::Line([a, b]) => a.lerp(*b, t),
            Curve::Cubic([p0, p1, p2, p3]) => {
                let u = 1.0 - t;
                let (b0, b1, b2, b3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                V2::new(
                    b0 * p0.x + b1 * p1.x + b2 * p2.x + b3 * p3.x,
                    b0 * p0.y + b1 * p1.y + b2 * p2.y + b3 * p3.y,
                )
            }
        }
    }

    /// Evaluate the curve at parameter `t ∈ [0, 1]`.
    pub fn eval(&self, t: f64) -> Result<V2, GeometryError> {
        check_t(t)?;
        Ok(self.point_unchecked(t))
    }

    /// First derivative with respect to `t` (mm per unit parameter).
    pub fn derivative(&self, t: f64) -> Result<V2, GeometryError> {
        check_t(t)?;
        Ok(self.d1(t))
    }

    fn d1(&self, t: f64) -> V2 {
        match self {
            Curve::Line([a, b]) => *b - *a,
            Curve::Cubic([p0, p1, p2, p3]) => {
                let u = 1.0 - t;
                (*p1 - *p0) * (3.0 * u * u)
                    + (*p2 - *p1) * (6.0 * u * t)
                    + (*p3 - *p2) * (3.0 * t * t)
            }
        }
    }

    fn d2(&self, t: f64) -> V2 {
        match self {
            Curve::Line(_) => V2::ZERO,
            Curve::Cubic([p0, p1, p2, p3]) => {
                let a = *p2 - *p1 * 2.0 + *p0;
                let b = *p3 - *p2 * 2.0 + *p1;
                a * (6.0 * (1.0 - t)) + b * (6.0 * t)
            }
        }
    }

    /// Unit tangent. Fails where the curve is stationary.
    pub fn tangent(&self, t: f64, tol: &ToleranceProfile) -> Result<V2, GeometryError> {
        check_t(t)?;
        let mut d = self.d1(t);
        if d.norm() <= tol.point_coincidence_mm {
            // Cusp-free fallback for coincident control points at an end: use
            // the direction to the next distinct control point.
            if let Curve::Cubic([p0, p1, p2, p3]) = self {
                d = if t <= tol.parameter_epsilon {
                    if (*p1 - *p0).norm() > tol.point_coincidence_mm {
                        *p1 - *p0
                    } else {
                        *p2 - *p0
                    }
                } else if t >= 1.0 - tol.parameter_epsilon {
                    if (*p3 - *p2).norm() > tol.point_coincidence_mm {
                        *p3 - *p2
                    } else {
                        *p3 - *p1
                    }
                } else {
                    d
                };
            }
        }
        let n = d.norm();
        if n <= tol.point_coincidence_mm || !n.is_finite() {
            return Err(GeometryError::UndefinedTangent(t));
        }
        Ok(d * (1.0 / n))
    }

    /// Unit left-hand normal (tangent rotated +90°).
    pub fn normal(&self, t: f64, tol: &ToleranceProfile) -> Result<V2, GeometryError> {
        Ok(self.tangent(t, tol)?.perp())
    }

    /// Signed curvature in 1/mm (positive = turning left).
    pub fn curvature(&self, t: f64, tol: &ToleranceProfile) -> Result<f64, GeometryError> {
        check_t(t)?;
        let d1 = self.d1(t);
        let n = d1.norm();
        if n <= tol.point_coincidence_mm {
            return Err(GeometryError::UndefinedTangent(t));
        }
        Ok(d1.cross(self.d2(t)) / (n * n * n))
    }

    fn gl(&self, a: f64, b: f64) -> f64 {
        let (h, m) = ((b - a) * 0.5, (a + b) * 0.5);
        let mut s = 0.0;
        for i in 0..5 {
            s += GL_W[i] * self.d1(m + h * GL_X[i]).norm();
        }
        s * h
    }

    fn adaptive_length(&self, a: f64, b: f64, whole: f64, tol_mm: f64, depth: u32) -> f64 {
        let m = (a + b) * 0.5;
        let (l, r) = (self.gl(a, m), self.gl(m, b));
        if depth >= MAX_DEPTH || (l + r - whole).abs() <= tol_mm {
            return l + r;
        }
        self.adaptive_length(a, m, l, tol_mm * 0.5, depth + 1)
            + self.adaptive_length(m, b, r, tol_mm * 0.5, depth + 1)
    }

    /// Arc length between two parameters (mm), accurate to `point_coincidence_mm`.
    pub fn length_between(
        &self,
        t0: f64,
        t1: f64,
        tol: &ToleranceProfile,
    ) -> Result<f64, GeometryError> {
        check_t(t0)?;
        check_t(t1)?;
        let (a, b) = if t0 <= t1 { (t0, t1) } else { (t1, t0) };
        let len = match self {
            Curve::Line([p, q]) => (*q - *p).norm() * (b - a),
            Curve::Cubic(_) => {
                self.adaptive_length(a, b, self.gl(a, b), tol.point_coincidence_mm, 0)
            }
        };
        if len.is_finite() {
            Ok(len)
        } else {
            Err(GeometryError::NonFinite)
        }
    }

    /// Total arc length (mm).
    pub fn length(&self, tol: &ToleranceProfile) -> Result<f64, GeometryError> {
        self.length_between(0.0, 1.0, tol)
    }

    /// Parameter at arc length `s` from the start (arc-length parameterisation).
    /// Deterministic bisection; error ≤ `point_coincidence_mm`.
    pub fn param_at_length(&self, s: f64, tol: &ToleranceProfile) -> Result<f64, GeometryError> {
        let total = self.length(tol)?;
        if !(s.is_finite() && s >= 0.0 && s <= total + tol.point_coincidence_mm) {
            return Err(GeometryError::LengthOutOfRange(s));
        }
        if let Curve::Line(_) = self {
            return Ok(if total > 0.0 {
                (s / total).min(1.0)
            } else {
                0.0
            });
        }
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for _ in 0..64 {
            let mid = (lo + hi) * 0.5;
            if self.length_between(0.0, mid, tol)? < s {
                lo = mid;
            } else {
                hi = mid;
            }
            if hi - lo <= tol.parameter_epsilon {
                break;
            }
        }
        Ok((lo + hi) * 0.5)
    }

    /// Split at `t` (de Casteljau). Both halves share the split point exactly.
    pub fn split(&self, t: f64) -> Result<(Curve, Curve), GeometryError> {
        check_t(t)?;
        Ok(match self {
            Curve::Line([a, b]) => {
                let m = a.lerp(*b, t);
                (Curve::Line([*a, m]), Curve::Line([m, *b]))
            }
            Curve::Cubic([p0, p1, p2, p3]) => {
                let (a, b, c) = (p0.lerp(*p1, t), p1.lerp(*p2, t), p2.lerp(*p3, t));
                let (d, e) = (a.lerp(b, t), b.lerp(c, t));
                let m = d.lerp(e, t);
                (Curve::Cubic([*p0, a, d, m]), Curve::Cubic([m, e, c, *p3]))
            }
        })
    }

    /// Tight axis-aligned bounding box.
    pub fn bbox(&self) -> BoundingBox {
        let mut bb = BoundingBox::from_point(self.start());
        bb.include(self.end());
        if let Curve::Cubic([p0, p1, p2, p3]) = self {
            // Roots of the derivative per axis: a t² + b t + c = 0.
            let axis = |q0: f64, q1: f64, q2: f64, q3: f64| -> [Option<f64>; 2] {
                let a = -q0 + 3.0 * q1 - 3.0 * q2 + q3;
                let b = 2.0 * (q0 - 2.0 * q1 + q2);
                let c = q1 - q0;
                if a == 0.0 {
                    return [if b != 0.0 { Some(-c / b) } else { None }, None];
                }
                let disc = b * b - 4.0 * a * c;
                if disc < 0.0 {
                    return [None, None];
                }
                let r = disc.sqrt();
                [Some((-b + r) / (2.0 * a)), Some((-b - r) / (2.0 * a))]
            };
            for t in axis(p0.x, p1.x, p2.x, p3.x)
                .into_iter()
                .chain(axis(p0.y, p1.y, p2.y, p3.y))
                .flatten()
            {
                if t > 0.0 && t < 1.0 {
                    bb.include(self.point_unchecked(t));
                }
            }
        }
        bb
    }

    /// Nearest point on the curve to `p`: returns `(t, distance_mm)`.
    pub fn nearest(&self, p: V2, tol: &ToleranceProfile) -> Result<(f64, f64), GeometryError> {
        if !p.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        if let Curve::Line([a, b]) = self {
            let ab = *b - *a;
            let len2 = ab.dot(ab);
            let t = if len2 > 0.0 {
                ((p - *a).dot(ab) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return Ok((t, (self.point_unchecked(t) - p).norm()));
        }
        // Coarse uniform sampling, then Newton refinement on the best candidates.
        const SAMPLES: u32 = 64;
        let mut best = (0.0, f64::INFINITY);
        for i in 0..=SAMPLES {
            let t = f64::from(i) / f64::from(SAMPLES);
            let d = (self.point_unchecked(t) - p).norm();
            if d < best.1 {
                best = (t, d);
            }
        }
        let mut t = best.0;
        for _ in 0..24 {
            let q = self.point_unchecked(t) - p;
            let (d1, d2) = (self.d1(t), self.d2(t));
            let f = q.dot(d1);
            let df = d1.dot(d1) + q.dot(d2);
            if df == 0.0 || !df.is_finite() {
                break;
            }
            let next = (t - f / df).clamp(0.0, 1.0);
            if (next - t).abs() <= tol.parameter_epsilon {
                t = next;
                break;
            }
            t = next;
        }
        let d = (self.point_unchecked(t) - p).norm();
        Ok(if d <= best.1 { (t, d) } else { best })
    }

    fn flat_enough(c: &[V2; 4], dev: f64) -> bool {
        // Max distance of inner control points from the chord bounds the deviation.
        let chord = c[3] - c[0];
        let len = chord.norm();
        let dist = |q: V2| {
            if len == 0.0 {
                (q - c[0]).norm()
            } else {
                (q - c[0]).cross(chord).abs() / len
            }
        };
        dist(c[1]).max(dist(c[2])) <= dev
    }

    fn flatten_into(c: [V2; 4], dev: f64, depth: u32, out: &mut Vec<V2>) {
        if depth >= MAX_DEPTH || Self::flat_enough(&c, dev) {
            out.push(c[3]);
            return;
        }
        if let Ok((Curve::Cubic(l), Curve::Cubic(r))) = Curve::Cubic(c).split(0.5) {
            Self::flatten_into(l, dev, depth + 1, out);
            Self::flatten_into(r, dev, depth + 1, out);
        }
    }

    /// Polyline whose maximum deviation from the curve is ≤
    /// `flattening_deviation_mm`. Includes both endpoints. Deterministic.
    pub fn flatten(&self, tol: &ToleranceProfile) -> Vec<V2> {
        match self {
            Curve::Line([a, b]) => vec![*a, *b],
            Curve::Cubic(c) => {
                let mut out = vec![c[0]];
                Self::flatten_into(*c, tol.flattening_deviation_mm, 0, &mut out);
                out
            }
        }
    }

    pub fn translate(&self, v: V2) -> Curve {
        match self {
            Curve::Line([a, b]) => Curve::Line([*a + v, *b + v]),
            Curve::Cubic([a, b, c, d]) => Curve::Cubic([*a + v, *b + v, *c + v, *d + v]),
        }
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    fn tol() -> ToleranceProfile {
        ToleranceProfile::synthetic_dev()
    }

    /// Small deterministic LCG for property-style tests (no `rand` in the kernel).
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
        }
        fn cubic(&mut self) -> Curve {
            let mut p = || V2::new(self.next() * 800.0 - 400.0, self.next() * 800.0 - 400.0);
            Curve::Cubic([p(), p(), p(), p()])
        }
    }

    fn dense_length(c: &Curve) -> f64 {
        let n = 200_000;
        let mut prev = c.point_unchecked(0.0);
        let mut s = 0.0;
        for i in 1..=n {
            let q = c.point_unchecked(f64::from(i) / f64::from(n));
            s += (q - prev).norm();
            prev = q;
        }
        s
    }

    #[test]
    fn line_basics() {
        let l = Curve::Line([V2::new(0.0, 0.0), V2::new(30.0, 40.0)]);
        assert_eq!(l.length(&tol()).unwrap(), 50.0);
        assert_eq!(l.eval(0.5).unwrap(), V2::new(15.0, 20.0));
        assert_eq!(l.tangent(0.3, &tol()).unwrap(), V2::new(0.6, 0.8));
        assert_eq!(l.curvature(0.3, &tol()).unwrap(), 0.0);
        assert_eq!(l.param_at_length(25.0, &tol()).unwrap(), 0.5);
        assert!(l.eval(1.5).is_err());
        assert!(l.eval(f64::NAN).is_err());
    }

    #[test]
    fn straight_cubic_length_equals_chord() {
        let c = Curve::Cubic([
            V2::new(0.0, 0.0),
            V2::new(10.0, 0.0),
            V2::new(20.0, 0.0),
            V2::new(30.0, 0.0),
        ]);
        assert!((c.length(&tol()).unwrap() - 30.0).abs() <= tol().point_coincidence_mm);
    }

    #[test]
    fn cubic_length_matches_dense_polyline() {
        let mut rng = Lcg(7);
        for _ in 0..20 {
            let c = rng.cubic();
            let (a, b) = (c.length(&tol()).unwrap(), dense_length(&c));
            assert!((a - b).abs() < 0.01, "adaptive {a} vs dense {b}");
        }
    }

    #[test]
    fn split_preserves_shape_and_length() {
        let mut rng = Lcg(11);
        for _ in 0..50 {
            let c = rng.cubic();
            let t = rng.next();
            let (l, r) = c.split(t).unwrap();
            assert_eq!(l.end(), r.start());
            let p = c.eval(t).unwrap();
            assert!((l.end() - p).norm() < 1.0e-6);
            let sum = l.length(&tol()).unwrap() + r.length(&tol()).unwrap();
            assert!((sum - c.length(&tol()).unwrap()).abs() < 0.005);
        }
    }

    #[test]
    fn bbox_contains_samples_and_is_tight() {
        let mut rng = Lcg(3);
        for _ in 0..50 {
            let c = rng.cubic();
            let bb = c.bbox();
            let mut sampled = BoundingBox::from_point(c.start());
            for i in 0..=2000 {
                let q = c.point_unchecked(f64::from(i) / 2000.0);
                assert!(bb.contains(q, 1.0e-9));
                sampled.include(q);
            }
            assert!((bb.min - sampled.min).norm() < 0.01 && (bb.max - sampled.max).norm() < 0.01);
        }
    }

    #[test]
    fn nearest_finds_projection() {
        let mut rng = Lcg(5);
        for _ in 0..50 {
            let c = rng.cubic();
            let t = rng.next();
            let on = c.point_unchecked(t);
            let (_, d) = c.nearest(on, &tol()).unwrap();
            assert!(
                d < 1.0e-6,
                "point on curve should have ~0 distance, got {d}"
            );
        }
        let l = Curve::Line([V2::new(0.0, 0.0), V2::new(100.0, 0.0)]);
        assert_eq!(l.nearest(V2::new(40.0, 7.0), &tol()).unwrap(), (0.4, 7.0));
        assert_eq!(l.nearest(V2::new(-5.0, 0.0), &tol()).unwrap(), (0.0, 5.0));
    }

    #[test]
    fn arc_length_parameterisation_round_trips() {
        let mut rng = Lcg(9);
        for _ in 0..10 {
            let c = rng.cubic();
            let total = c.length(&tol()).unwrap();
            for k in [0.0, 0.1, 0.5, 0.9, 1.0] {
                let t = c.param_at_length(total * k, &tol()).unwrap();
                let s = c.length_between(0.0, t, &tol()).unwrap();
                assert!((s - total * k).abs() < 0.002, "s={s} want {}", total * k);
            }
            assert!(c.param_at_length(total + 1.0, &tol()).is_err());
        }
    }

    #[test]
    fn flatten_respects_deviation() {
        let mut rng = Lcg(13);
        let t = tol();
        for _ in 0..20 {
            let c = rng.cubic();
            let poly = c.flatten(&t);
            assert_eq!(poly[0], c.start());
            assert_eq!(*poly.last().unwrap(), c.end());
            for i in 0..=500 {
                let q = c.point_unchecked(f64::from(i) / 500.0);
                let d = poly
                    .windows(2)
                    .map(|w| Curve::Line([w[0], w[1]]).nearest(q, &t).unwrap().1)
                    .fold(f64::INFINITY, f64::min);
                assert!(d <= t.flattening_deviation_mm + 1.0e-9, "deviation {d}");
            }
        }
    }

    #[test]
    fn tangent_handles_coincident_controls_and_degenerate() {
        let c = Curve::Cubic([
            V2::new(0.0, 0.0),
            V2::new(0.0, 0.0),
            V2::new(10.0, 10.0),
            V2::new(20.0, 0.0),
        ]);
        let t0 = c.tangent(0.0, &tol()).unwrap();
        assert!((t0 - V2::new(1.0, 1.0) * (1.0 / 2.0_f64.sqrt())).norm() < 1.0e-12);
        let p = Curve::Cubic([V2::new(1.0, 1.0); 4]);
        assert!(matches!(
            p.tangent(0.5, &tol()),
            Err(GeometryError::UndefinedTangent(_))
        ));
        let left = Curve::Line([V2::new(0.0, 0.0), V2::new(10.0, 0.0)])
            .normal(0.0, &tol())
            .unwrap();
        assert_eq!(left, V2::new(0.0, 1.0));
    }

    #[test]
    fn curvature_of_left_turn_is_positive() {
        let c = Curve::Cubic([
            V2::new(0.0, 0.0),
            V2::new(10.0, 0.0),
            V2::new(20.0, 10.0),
            V2::new(20.0, 20.0),
        ]);
        assert!(c.curvature(0.5, &tol()).unwrap() > 0.0);
    }

    #[test]
    fn results_are_bitwise_repeatable() {
        let c = Lcg(21).cubic();
        let a: Vec<u64> = c
            .flatten(&tol())
            .iter()
            .flat_map(|p| [p.x.to_bits(), p.y.to_bits()])
            .collect();
        let b: Vec<u64> = c
            .flatten(&tol())
            .iter()
            .flat_map(|p| [p.x.to_bits(), p.y.to_bits()])
            .collect();
        assert_eq!(a, b);
        assert_eq!(
            c.length(&tol()).unwrap().to_bits(),
            c.length(&tol()).unwrap().to_bits()
        );
    }

    #[test]
    fn from_segment_resolves_anchors() {
        let mut fx = pattern_domain::synthetic::Fx::new("curve");
        let m = pattern_domain::MaterialId::generate(&mut fx.ids);
        let piece = fx.piece("front", m, 0.0);
        for s in &piece.segments {
            let c = Curve::from_segment(&piece, s).unwrap();
            assert_eq!(
                c.start(),
                V2::from(piece.anchor(s.start_anchor).unwrap().position)
            );
        }
        let mut broken = piece.clone();
        let removed = broken.segments[0].start_anchor;
        broken.anchors.retain(|a| a.anchor_id != removed);
        assert_eq!(
            Curve::from_segment(&broken, &broken.segments[0]),
            Err(GeometryError::AnchorInvalidated(removed))
        );
    }
}
