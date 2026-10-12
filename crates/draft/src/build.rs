//! Turn an evaluated draft into a CGDM project plus a geometry-only report.

use crate::eval::{axis_vec, env_from, Evaluated};
use crate::lang::{AllowanceKind, Dir, Draft, Edge, GrainPolicy, MarkDef, Mirror, PieceDef};
use crate::DraftError;
use pattern_domain::*;
use pattern_geometry::loops::{loop_signed_area, polygon_signed_area};
use pattern_geometry::{Curve, V2};
use pattern_validation::{validate_project, ValidationLevel};
use serde::Serialize;
use std::collections::BTreeMap;

pub const REPORT_SCHEMA: &str = "pattern-draft-report/0.1";
/// Sub-curves examined on each side of a corner when trimming inset edges.
pub const MAX_JOIN_SEARCH: usize = 16;
/// Largest sewing-line segment count per piece after offsetting.
pub const MAX_OUTLINE_SEGMENTS: usize = 4_000;
pub const ENGINE_VERSION: &str = concat!("pattern_draft/", env!("CARGO_PKG_VERSION"));
/// The only status the runtime accepts until the Phase 2 approval path exists.
pub const STATUS_INTERNAL_PROTOTYPE: &str = "internal_prototype";
pub const PROTOTYPE_NOTICE: &str =
    "INTERNAL PROTOTYPE — NOT FOR PRODUCTION OR CUTTING; not reviewed by a Pattern SME";

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PointRow {
    pub name: String,
    pub x_mm: f64,
    pub y_mm: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EdgeRow {
    pub from: String,
    pub to: String,
    pub kind: &'static str,
    pub length_mm: f64,
    /// Seam allowance outside this sewing-line edge (when the piece declares allowances).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowance_mm: Option<f64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PieceRow {
    pub code: String,
    pub name: String,
    /// Sewing-line perimeter and area.
    pub perimeter_mm: f64,
    pub area_mm2: f64,
    /// Derived cutting line (when the piece declares allowances).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_perimeter_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_area_mm2: Option<f64>,
    pub edges: Vec<EdgeRow>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct MeasureRow {
    pub code: String,
    pub piece: String,
    pub from: String,
    pub to: String,
    pub length_mm: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct DraftReport {
    pub schema_version: &'static str,
    pub engine_version: &'static str,
    pub draft: String,
    pub draft_version: u32,
    pub garment: String,
    pub status: String,
    pub notice: &'static str,
    pub sources: Vec<String>,
    pub points: Vec<PointRow>,
    pub pieces: Vec<PieceRow>,
    pub measures: Vec<MeasureRow>,
    /// Largest deviation (mm) of a fitted sewing-line offset from the exact offset;
    /// bounded by the profile's flattening deviation.
    pub allowance_offset_max_error_mm: f64,
    /// Open questions the draft leaves to a Pattern SME (e.g. unspecified dart widths).
    pub open_items: Vec<String>,
    pub validation_level: ValidationLevel,
    /// Rule IDs of every validation finding (the restriction block is expected).
    pub validation_findings: Vec<&'static str>,
}

/// Identity overrides for the produced project (defaults are deterministic).
#[derive(Debug, Clone, Default)]
pub struct Identity {
    pub tenant: Option<TenantId>,
    pub project: Option<ProjectId>,
    pub revision: Option<RevisionId>,
}

fn pt(line: usize, v: V2) -> Result<Point2, DraftError> {
    v.to_point().map_err(|e| DraftError::Evaluation {
        line,
        message: e.to_string(),
    })
}

fn safe_unit(tol: &ToleranceProfile, v: V2) -> Option<V2> {
    let n = v.norm();
    (n.is_finite() && !tol.is_degenerate_length(n)).then(|| v * (1.0 / n))
}

/// Tangent directions of a curve through `pts` (travel direction at each point).
/// Interior points use the chord between neighbours; free ends reflect the
/// neighbouring tangent about the end chord. Uses only + - * / sqrt.
pub fn tangents(
    tol: &ToleranceProfile,
    pts: &[V2],
    start: Option<V2>,
    end: Option<V2>,
) -> Option<Vec<V2>> {
    let n = pts.len();
    let mut t: Vec<Option<V2>> = vec![None; n];
    t[0] = start;
    t[n - 1] = end;
    for i in 1..n - 1 {
        t[i] = Some(safe_unit(tol, pts[i + 1] - pts[i - 1])?);
    }
    let reflect =
        |chord: V2, neighbour: V2| -> V2 { chord * (2.0 * chord.dot(neighbour)) - neighbour };
    if n == 2 {
        let c = safe_unit(tol, pts[1] - pts[0])?;
        match (t[0], t[1]) {
            (None, None) => {
                t[0] = Some(c);
                t[1] = Some(c);
            }
            (None, Some(e)) => t[0] = Some(safe_unit(tol, reflect(c, e))?),
            (Some(s), None) => t[1] = Some(safe_unit(tol, reflect(c, s))?),
            _ => {}
        }
    } else {
        if t[0].is_none() {
            let c = safe_unit(tol, pts[1] - pts[0])?;
            t[0] = Some(safe_unit(tol, reflect(c, t[1]?))?);
        }
        if t[n - 1].is_none() {
            let c = safe_unit(tol, pts[n - 1] - pts[n - 2])?;
            t[n - 1] = Some(safe_unit(tol, reflect(c, t[n - 2]?))?);
        }
    }
    t.into_iter().collect()
}

struct PieceBuilder<'a> {
    ids: &'a mut DeterministicIdSource,
    points: &'a BTreeMap<String, V2>,
    anchors: Vec<Anchor>,
    by_name: BTreeMap<String, AnchorId>,
    segments: Vec<CurveSegment>,
}

impl PieceBuilder<'_> {
    /// Outline anchor at an explicit (possibly offset) position.
    fn anchor_at(&mut self, line: usize, name: &str, p: V2) -> Result<AnchorId, DraftError> {
        if let Some(id) = self.by_name.get(name) {
            return Ok(*id);
        }
        let id = AnchorId::generate(self.ids);
        self.anchors.push(Anchor {
            anchor_id: id,
            kind: AnchorKind::Vertex,
            semantic_code: Some(name.to_string()),
            position: pt(line, p)?,
        });
        self.by_name.insert(name.to_string(), id);
        Ok(id)
    }
    fn anchor(
        &mut self,
        line: usize,
        name: &str,
        kind: AnchorKind,
    ) -> Result<AnchorId, DraftError> {
        if let Some(id) = self.by_name.get(name) {
            if kind == AnchorKind::Vertex {
                if let Some(a) = self.anchors.iter_mut().find(|a| a.anchor_id == *id) {
                    a.kind = AnchorKind::Vertex;
                }
            }
            return Ok(*id);
        }
        let p = *self.points.get(name).ok_or_else(|| DraftError::Reference {
            line,
            message: format!("point '{name}' is not defined"),
        })?;
        let id = AnchorId::generate(self.ids);
        self.anchors.push(Anchor {
            anchor_id: id,
            kind,
            semantic_code: Some(name.to_string()),
            position: pt(line, p)?,
        });
        self.by_name.insert(name.to_string(), id);
        Ok(id)
    }
    fn segment(
        &mut self,
        line: usize,
        a: &str,
        b: &str,
        role: SegmentRole,
        geometry: SegmentGeometry,
    ) -> Result<SegmentId, DraftError> {
        if a == b {
            return Err(DraftError::Reference {
                line,
                message: format!("segment from '{a}' to itself"),
            });
        }
        let s = self.anchor(line, a, AnchorKind::Vertex)?;
        let e = self.anchor(line, b, AnchorKind::Vertex)?;
        let id = SegmentId::generate(self.ids);
        self.segments.push(CurveSegment {
            segment_id: id,
            role,
            start_anchor: s,
            end_anchor: e,
            geometry,
        });
        Ok(id)
    }
}

fn dir_vec(
    tol: &ToleranceProfile,
    points: &BTreeMap<String, V2>,
    line: usize,
    at: V2,
    d: &Dir,
) -> Result<V2, DraftError> {
    let env = env_from(
        &points
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect::<Vec<_>>(),
        tol,
    );
    let v = match d {
        Dir::Axis(a) => axis_vec(*a),
        Dir::Along(a, b) => env.point(line, b)? - env.point(line, a)?,
        Dir::Toward(a) => env.point(line, a)? - at,
    };
    safe_unit(tol, v).ok_or_else(|| DraftError::Evaluation {
        line,
        message: "tangent direction has no length".into(),
    })
}

struct BuiltPiece {
    piece: PatternPiece,
    open_items: Vec<String>,
    offset_error: f64,
}

/// One outline segment between two named points.
#[derive(Debug, Clone)]
struct OutlineSeg {
    line: usize,
    from: String,
    to: String,
    curve: Curve,
}

/// A final sew-perimeter segment with its cut allowance (if allowances are declared).
#[derive(Debug, Clone)]
struct FinalSeg {
    line: usize,
    from: String,
    to: String,
    curve: Curve,
    cut_width: Option<f64>,
}

fn point_of(points: &BTreeMap<String, V2>, line: usize, n: &str) -> Result<V2, DraftError> {
    points.get(n).copied().ok_or_else(|| DraftError::Reference {
        line,
        message: format!("point '{n}' is not defined"),
    })
}

fn signed_area(segs: &[OutlineSeg], tol: &ToleranceProfile) -> f64 {
    let mut pts = Vec::new();
    for s in segs {
        let f = s.curve.flatten(tol);
        pts.extend_from_slice(&f[..f.len() - 1]);
    }
    polygon_signed_area(&pts)
}

fn move_start(c: &mut Curve, to: V2) {
    match c {
        Curve::Line([a, _]) => *a = to,
        Curve::Cubic([a, c1, _, _]) => {
            let d = to - *a;
            *a = to;
            *c1 = *c1 + d;
        }
    }
}

fn move_end(c: &mut Curve, to: V2) {
    match c {
        Curve::Line([_, b]) => *b = to,
        Curve::Cubic([_, _, c2, b]) => {
            let d = to - *b;
            *b = to;
            *c2 = *c2 + d;
        }
    }
}

/// Assign allowances to outline segments, offset `included` ones inward to the
/// sewing line, and re-join neighbours at corners. Without allowance statements
/// the drafted outline is returned unchanged (no cut widths).
fn apply_allowances(
    def: &PieceDef,
    drafted: &[OutlineSeg],
    tol: &ToleranceProfile,
) -> Result<(Vec<FinalSeg>, f64), DraftError> {
    let rerr = |line: usize, m: String| DraftError::Reference { line, message: m };
    if def.allowances.is_empty() {
        return Ok((
            drafted
                .iter()
                .map(|d| FinalSeg {
                    line: d.line,
                    from: d.from.clone(),
                    to: d.to.clone(),
                    curve: d.curve,
                    cut_width: None,
                })
                .collect(),
            0.0,
        ));
    }
    let n = drafted.len();
    let mut assigned: Vec<Option<(f64, AllowanceKind)>> = vec![None; n];
    for a in &def.allowances {
        let w = a.width_mm.expect("evaluated");
        let start = drafted
            .iter()
            .position(|d| d.from == a.from)
            .ok_or_else(|| {
                rerr(
                    a.line,
                    format!(
                        "allowance: '{}' does not start an outline edge of '{}'",
                        a.from, def.code
                    ),
                )
            })?;
        let mut k = start;
        loop {
            if assigned[k].is_some() {
                return Err(rerr(
                    a.line,
                    format!(
                        "allowance: edge {} → {} already has an allowance",
                        drafted[k].from, drafted[k].to
                    ),
                ));
            }
            assigned[k] = Some((w, a.kind));
            if drafted[k].to == a.to {
                break;
            }
            k = (k + 1) % n;
            if k == start {
                return Err(rerr(
                    a.line,
                    format!(
                        "allowance: '{}' is not on the outline of '{}'",
                        a.to, def.code
                    ),
                ));
            }
        }
    }
    if let Some(k) = assigned.iter().position(Option::is_none) {
        return Err(rerr(
            def.line,
            format!(
                "piece '{}': edge {} → {} has no allowance (every edge needs one when any is declared; 0mm is allowed)",
                def.code, drafted[k].from, drafted[k].to
            ),
        ));
    }
    // An inset must leave a piece: refuse allowances wider than half the piece.
    let mut lo = V2::new(f64::INFINITY, f64::INFINITY);
    let mut hi = V2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    for d in drafted {
        for q in d.curve.control_points() {
            lo = V2::new(lo.x.min(q.x), lo.y.min(q.y));
            hi = V2::new(hi.x.max(q.x), hi.y.max(q.y));
        }
    }
    let span = (hi.x - lo.x).min(hi.y - lo.y);
    for a in &def.allowances {
        if a.kind == AllowanceKind::Included && 2.0 * a.width_mm.expect("evaluated") >= span {
            return Err(DraftError::Evaluation {
                line: a.line,
                message: format!("allowance is wider than half of piece '{}'", def.code),
            });
        }
    }
    // Inward = left of travel for a counter-clockwise outline.
    let inward = if signed_area(drafted, tol) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let mut max_err = 0.0_f64;
    let mut groups: Vec<Vec<FinalSeg>> = Vec::with_capacity(n);
    let mut insets: Vec<f64> = Vec::with_capacity(n);
    for (d, a) in drafted.iter().zip(&assigned) {
        let (w, kind) = a.expect("checked");
        let inset = if kind == AllowanceKind::Included {
            w
        } else {
            0.0
        };
        insets.push(inset);
        let (parts, err) = if inset == 0.0 {
            (vec![d.curve], 0.0)
        } else {
            pattern_geometry::offset::offset_curve(&d.curve, inward * inset, tol).map_err(|e| {
                DraftError::Evaluation {
                    line: d.line,
                    message: format!("offset {} → {}: {e}", d.from, d.to),
                }
            })?
        };
        max_err = max_err.max(err);
        let k = parts.len();
        let name = |i: usize| -> String {
            if i == 0 {
                d.from.clone()
            } else if i == k {
                d.to.clone()
            } else {
                format!("{}_s{i}", d.from)
            }
        };
        groups.push(
            parts
                .into_iter()
                .enumerate()
                .map(|(i, c)| FinalSeg {
                    line: d.line,
                    from: name(i),
                    to: name(i + 1),
                    curve: c,
                    cut_width: Some(w),
                })
                .collect(),
        );
    }
    // Re-join consecutive groups at each outline vertex: trim where the inset
    // curves overlap (convex corners), extend along the tangents where they gap.
    for g in 0..n {
        let h = (g + 1) % n;
        let vertex = drafted[h].from.clone();
        let join_err = |m: &str| DraftError::Evaluation {
            line: drafted[h].line,
            message: format!("allowance: cannot join the sewing line at '{vertex}' ({m})"),
        };
        let ea = groups[g].last().expect("non-empty").curve.end();
        let sb = groups[h][0].curve.start();
        if (ea - sb).norm() <= tol.point_coincidence_mm {
            let m = (ea + sb) * 0.5;
            move_end(&mut groups[g].last_mut().expect("non-empty").curve, m);
            move_start(&mut groups[h][0].curve, m);
            continue;
        }
        // Overlap: search the incoming chain backwards and the outgoing chain forwards.
        let mut cut: Option<(usize, usize, f64, f64, V2)> = None;
        let (gl, hl) = (groups[g].len(), groups[h].len());
        'search: for i in (gl.saturating_sub(MAX_JOIN_SEARCH)..gl).rev() {
            for j in 0..hl.min(MAX_JOIN_SEARCH) {
                if let Some((ta, tb, x)) = pattern_geometry::offset::curve_crossing(
                    &groups[g][i].curve,
                    &groups[h][j].curve,
                )
                .map_err(|e| join_err(&e.to_string()))?
                {
                    cut = Some((i, j, ta, tb, x));
                    break 'search;
                }
            }
        }
        if let Some((i, j, ta, tb, x)) = cut {
            let end_name = groups[g].last().expect("non-empty").to.clone();
            let start_name = groups[h][0].from.clone();
            groups[g].truncate(i + 1);
            groups[h].drain(..j);
            let last = groups[g].last_mut().expect("non-empty");
            let (keep, _) = last.curve.split(ta).map_err(|e| join_err(&e.to_string()))?;
            last.curve = keep;
            last.to = end_name;
            move_end(&mut last.curve, x);
            let first = &mut groups[h][0];
            let (_, keep) = first
                .curve
                .split(tb)
                .map_err(|e| join_err(&e.to_string()))?;
            first.curve = keep;
            first.from = start_name;
            move_start(&mut first.curve, x);
            continue;
        }
        // Gap: extend both along their end tangents to where they meet.
        let ta = groups[g]
            .last()
            .expect("non-empty")
            .curve
            .tangent(1.0, tol)
            .map_err(|e| join_err(&e.to_string()))?;
        let tb = groups[h][0]
            .curve
            .tangent(0.0, tol)
            .map_err(|e| join_err(&e.to_string()))?;
        let x = pattern_geometry::offset::line_intersection(ea, ta, sb, tb, tol).ok_or_else(|| {
            join_err("the allowance changes across a smooth join; give both sides the same allowance or make it a corner")
        })?;
        // A join may slide each end along its tangent by at most the mitre reach.
        let reach =
            pattern_geometry::offset::MITER_LIMIT * insets[g].max(insets[h]) + tol.loop_closure_mm;
        if (x - ea).norm() > reach || (x - sb).norm() > reach {
            return Err(join_err(
                "the inset edges meet too far from the corner; reduce the allowance",
            ));
        }
        move_end(&mut groups[g].last_mut().expect("non-empty").curve, x);
        move_start(&mut groups[h][0].curve, x);
    }
    if groups.iter().map(Vec::len).sum::<usize>() > MAX_OUTLINE_SEGMENTS {
        return Err(DraftError::Budget(format!(
            "piece '{}' needs too many outline segments",
            def.code
        )));
    }
    for f in groups.iter().flatten() {
        if f.from.len() > 64 {
            return Err(rerr(
                f.line,
                format!(
                    "generated point name '{}' is longer than 64 characters",
                    f.from
                ),
            ));
        }
    }
    Ok((groups.into_iter().flatten().collect(), max_err))
}

/// Position of a `mark`: `distance` along the sewing line from point `at`,
/// forward (loop order) or back.
fn mark_position(
    finals: &[FinalSeg],
    curves: &[(SegmentId, Curve)],
    m: &MarkDef,
    tol: &ToleranceProfile,
) -> Result<AnchorRef, DraftError> {
    let rerr = |msg: String| DraftError::Reference {
        line: m.line,
        message: msg,
    };
    let geo = |e: pattern_geometry::GeometryError| DraftError::Evaluation {
        line: m.line,
        message: e.to_string(),
    };
    let n = finals.len();
    let d = m.distance_mm.expect("evaluated");
    let lens: Vec<f64> = curves
        .iter()
        .map(|(_, c)| c.length(tol))
        .collect::<Result<_, _>>()
        .map_err(geo)?;
    let total: f64 = lens.iter().sum();
    if d > total {
        return Err(rerr(format!(
            "mark '{}' is further than the outline length",
            m.code
        )));
    }
    let mut remaining = d;
    if m.forward {
        let mut k = finals.iter().position(|f| f.from == m.at).ok_or_else(|| {
            rerr(format!(
                "mark '{}': '{}' is not an outline point",
                m.code, m.at
            ))
        })?;
        for _ in 0..=n {
            if remaining <= lens[k] {
                let t = curves[k].1.param_at_length(remaining, tol).map_err(geo)?;
                return Ok(AnchorRef::SegmentParameter {
                    segment_id: curves[k].0,
                    t,
                });
            }
            remaining -= lens[k];
            k = (k + 1) % n;
        }
    } else {
        let mut k = finals.iter().position(|f| f.to == m.at).ok_or_else(|| {
            rerr(format!(
                "mark '{}': '{}' is not an outline point",
                m.code, m.at
            ))
        })?;
        for _ in 0..=n {
            if remaining <= lens[k] {
                let t = curves[k]
                    .1
                    .param_at_length(lens[k] - remaining, tol)
                    .map_err(geo)?;
                return Ok(AnchorRef::SegmentParameter {
                    segment_id: curves[k].0,
                    t,
                });
            }
            remaining -= lens[k];
            k = (k + n - 1) % n;
        }
    }
    Err(rerr(format!("mark '{}' could not be placed", m.code)))
}

fn build_piece(
    ids: &mut DeterministicIdSource,
    points: &BTreeMap<String, V2>,
    def: &PieceDef,
    material: MaterialId,
    provenance: &Provenance,
    sources: &[String],
    tol: &ToleranceProfile,
) -> Result<BuiltPiece, DraftError> {
    let line = def.line;
    let rerr = |line: usize, m: String| DraftError::Reference { line, message: m };
    if def.outline.len() < 2 {
        return Err(rerr(
            line,
            format!("piece '{}' needs at least two outline edges", def.code),
        ));
    }
    // Edges must chain end-to-start and close.
    for w in 0..def.outline.len() {
        let (l, e) = &def.outline[w];
        let (_, next) = &def.outline[(w + 1) % def.outline.len()];
        if e.last() != next.first() {
            return Err(rerr(
                *l,
                format!(
                    "outline of '{}' is not continuous: edge ends at '{}' but the next edge starts at '{}'",
                    def.code,
                    e.last(),
                    next.first()
                ),
            ));
        }
    }
    // 1. Drafted outline as curves, in loop order.
    let mut drafted: Vec<OutlineSeg> = Vec::new();
    for (l, e) in &def.outline {
        match e {
            Edge::Line(a, c) => {
                let pa = point_of(points, *l, a)?;
                let pc = point_of(points, *l, c)?;
                drafted.push(OutlineSeg {
                    line: *l,
                    from: a.clone(),
                    to: c.clone(),
                    curve: Curve::Line([pa, pc]),
                });
            }
            Edge::Curve {
                points: names,
                start,
                end,
            } => {
                let pts: Vec<V2> = names
                    .iter()
                    .map(|n| point_of(points, *l, n))
                    .collect::<Result<_, _>>()?;
                let s = start
                    .as_ref()
                    .map(|d| dir_vec(tol, points, *l, pts[0], d))
                    .transpose()?;
                let en = end
                    .as_ref()
                    .map(|d| dir_vec(tol, points, *l, pts[pts.len() - 1], d))
                    .transpose()?;
                let tg = tangents(tol, &pts, s, en).ok_or_else(|| DraftError::Evaluation {
                    line: *l,
                    message: "curve has coincident points".into(),
                })?;
                for i in 0..pts.len() - 1 {
                    let h = (pts[i + 1] - pts[i]).norm() / 3.0;
                    drafted.push(OutlineSeg {
                        line: *l,
                        from: names[i].clone(),
                        to: names[i + 1].clone(),
                        curve: Curve::Cubic([
                            pts[i],
                            pts[i] + tg[i] * h,
                            pts[i + 1] - tg[i + 1] * h,
                            pts[i + 1],
                        ]),
                    });
                }
            }
        }
    }
    for d in &drafted {
        if d.from == d.to {
            return Err(rerr(d.line, format!("segment from '{}' to itself", d.from)));
        }
    }
    // 2. Seam allowances: sewing line + cut widths (ADR-0003).
    let (finals, offset_error) = apply_allowances(def, &drafted, tol)?;
    // 3. Anchors and segments.
    let mut b = PieceBuilder {
        ids,
        points,
        anchors: vec![],
        by_name: BTreeMap::new(),
        segments: vec![],
    };
    let piece_id = PieceId::generate(b.ids);
    let revision_id = RevisionId::generate(b.ids);
    let mut loop_ids = Vec::new();
    let mut seam_allowances = Vec::new();
    let mut loop_curves: Vec<(SegmentId, Curve)> = Vec::new();
    for f in &finals {
        let s = b.anchor_at(f.line, &f.from, f.curve.start())?;
        let e = b.anchor_at(f.line, &f.to, f.curve.end())?;
        let geometry = match f.curve {
            Curve::Line(_) => SegmentGeometry::Line,
            Curve::Cubic([_, c1, c2, _]) => SegmentGeometry::CubicBezier {
                control_1: pt(f.line, c1)?,
                control_2: pt(f.line, c2)?,
            },
        };
        let id = SegmentId::generate(b.ids);
        b.segments.push(CurveSegment {
            segment_id: id,
            role: SegmentRole::Perimeter,
            start_anchor: s,
            end_anchor: e,
            geometry,
        });
        if let Some(w) = f.cut_width {
            seam_allowances.push(SeamAllowance {
                segment_id: id,
                width_mm: w,
            });
        }
        loop_ids.push(id);
        loop_curves.push((id, f.curve));
    }
    let mut features = Vec::new();
    let mut open_items = Vec::new();
    for (code, a, c) in &def.internals {
        let sid = b.segment(line, a, c, SegmentRole::Internal, SegmentGeometry::Line)?;
        features.push(PatternFeature {
            feature_id: FeatureId::generate(b.ids),
            kind: FeatureKind::InternalLine,
            semantic_code: code.clone(),
            anchor: AnchorRef::Anchor {
                anchor_id: b.by_name[a],
            },
            segment_ids: vec![sid],
            attributes: BTreeMap::new(),
        });
    }
    for dd in &def.darts {
        let (code, a, c) = (&dd.code, &dd.from, &dd.tip);
        let sid = b.segment(dd.line, a, c, SegmentRole::Internal, SegmentGeometry::Line)?;
        let mut attributes = BTreeMap::new();
        match dd.width_mm {
            Some(w) => {
                attributes.insert("width_mm".into(), AttributeValue::Number(w));
            }
            None => {
                attributes.insert(
                    "width_status".into(),
                    AttributeValue::Text("SME_REQUIRED".into()),
                );
                open_items.push(format!(
                    "{}: dart '{code}' is drawn as its centre line only; the dart width is not given by the draft (SME_REQUIRED)",
                    def.code
                ));
            }
        }
        features.push(PatternFeature {
            feature_id: FeatureId::generate(b.ids),
            kind: FeatureKind::Dart,
            semantic_code: code.clone(),
            anchor: AnchorRef::Anchor {
                anchor_id: b.by_name[a],
            },
            segment_ids: vec![sid],
            attributes,
        });
    }
    let outline_names: Vec<&str> = def
        .outline
        .iter()
        .flat_map(|(_, e)| match e {
            Edge::Line(a, c) => vec![a.as_str(), c.as_str()],
            Edge::Curve { points, .. } => points.iter().map(String::as_str).collect(),
        })
        .collect();
    for (code, a) in &def.notches {
        if !outline_names.contains(&a.as_str()) {
            return Err(rerr(
                line,
                format!("notch '{code}' must sit on an outline point"),
            ));
        }
        features.push(PatternFeature {
            feature_id: FeatureId::generate(b.ids),
            kind: FeatureKind::Notch,
            semantic_code: code.clone(),
            anchor: AnchorRef::Anchor {
                anchor_id: b.by_name[a],
            },
            segment_ids: vec![],
            attributes: BTreeMap::new(),
        });
    }
    for m in &def.marks {
        let anchor = mark_position(&finals, &loop_curves, m, tol)?;
        features.push(PatternFeature {
            feature_id: FeatureId::generate(b.ids),
            kind: FeatureKind::Notch,
            semantic_code: m.code.clone(),
            anchor,
            segment_ids: vec![],
            attributes: BTreeMap::new(),
        });
    }
    let (ga, gb, gp) = def
        .grain
        .as_ref()
        .ok_or_else(|| rerr(line, format!("piece '{}' needs a grain line", def.code)))?;
    let grain = GrainDefinition {
        start: pt(
            line,
            *points
                .get(ga)
                .ok_or_else(|| rerr(line, format!("point '{ga}' is not defined")))?,
        )?,
        end: pt(
            line,
            *points
                .get(gb)
                .ok_or_else(|| rerr(line, format!("point '{gb}' is not defined")))?,
        )?,
        rotation_policy: match gp {
            GrainPolicy::Fixed => GrainRotation::Fixed,
            GrainPolicy::Allow180 => GrainRotation::Allow180,
        },
    };
    let first_anchor = b.by_name[def.outline[0].1.first()];
    let mut annotations = vec![Annotation {
        annotation_id: AnnotationId::generate(b.ids),
        key: "restriction".into(),
        value: PROTOTYPE_NOTICE.into(),
        placement: AnchorRef::Anchor {
            anchor_id: first_anchor,
        },
    }];
    for s in sources {
        annotations.push(Annotation {
            annotation_id: AnnotationId::generate(b.ids),
            key: "source".into(),
            value: s.clone(),
            placement: AnchorRef::Anchor {
                anchor_id: first_anchor,
            },
        });
    }
    let loop_id = LoopId::generate(b.ids);
    let mut piece = PatternPiece {
        piece_id,
        revision_id,
        name: def.name.clone(),
        piece_code: def.code.clone(),
        material_ref: material,
        cut_quantity: def.quantity,
        mirror_policy: match def.mirror {
            Mirror::None => MirrorPolicy::None,
            Mirror::Pair => MirrorPolicy::Pair,
            Mirror::OnFold => MirrorPolicy::OnFold,
        },
        anchors: b.anchors,
        segments: b.segments,
        sew_perimeter: CurveLoop {
            loop_id,
            segment_ids: loop_ids,
            orientation: Orientation::CounterClockwise,
            closure_tolerance: tol.reference(),
        },
        seam_allowances,
        features,
        grain,
        annotations,
        provenance: provenance.clone(),
        extensions: ExtensionMap::default(),
    };
    piece.normalise();
    let area = loop_signed_area(&piece, &piece.sew_perimeter, tol).map_err(|e| {
        DraftError::Evaluation {
            line,
            message: format!("piece '{}': {e}", def.code),
        }
    })?;
    if area < 0.0 {
        piece.sew_perimeter.orientation = Orientation::Clockwise;
    }
    piece
        .check_integrity()
        .map_err(|e| rerr(line, format!("piece '{}': {e}", def.code)))?;
    Ok(BuiltPiece {
        piece,
        open_items,
        offset_error,
    })
}

fn piece_row(piece: &PatternPiece, tol: &ToleranceProfile) -> Result<PieceRow, DraftError> {
    let mut edges = Vec::new();
    let mut perimeter = 0.0;
    let code = |id: AnchorId| {
        piece
            .anchor(id)
            .and_then(|a| a.semantic_code.clone())
            .unwrap_or_default()
    };
    for sid in &piece.sew_perimeter.segment_ids {
        let seg = piece.segment(*sid).expect("integrity checked");
        let c = Curve::from_segment(piece, seg).map_err(|e| DraftError::Evaluation {
            line: 0,
            message: e.to_string(),
        })?;
        let len = c.length(tol).map_err(|e| DraftError::Evaluation {
            line: 0,
            message: e.to_string(),
        })?;
        perimeter += len;
        edges.push(EdgeRow {
            from: code(seg.start_anchor),
            to: code(seg.end_anchor),
            kind: match seg.geometry {
                SegmentGeometry::Line => "line",
                SegmentGeometry::CubicBezier { .. } => "curve",
            },
            length_mm: len,
            allowance_mm: piece.seam_allowance(*sid),
        });
    }
    let area = loop_signed_area(piece, &piece.sew_perimeter, tol)
        .map_err(|e| DraftError::Evaluation {
            line: 0,
            message: e.to_string(),
        })?
        .abs();
    let cut =
        pattern_geometry::offset::cut_line(piece, tol).map_err(|e| DraftError::Evaluation {
            line: 0,
            message: e.to_string(),
        })?;
    let (cut_perimeter_mm, cut_area_mm2) = match cut {
        Some(c) => {
            let n = c.len();
            let per: f64 = (0..n).map(|i| (c[(i + 1) % n] - c[i]).norm()).sum();
            (Some(per), Some(pattern_geometry::offset::polygon_area(&c)))
        }
        None => (None, None),
    };
    Ok(PieceRow {
        code: piece.piece_code.clone(),
        name: piece.name.clone(),
        perimeter_mm: perimeter,
        area_mm2: area,
        cut_perimeter_mm,
        cut_area_mm2,
        edges,
    })
}

fn measure(row: &PieceRow, from: &str, to: &str) -> Option<f64> {
    let n = row.edges.len();
    let start = row.edges.iter().position(|e| e.from == from)?;
    let mut total = 0.0;
    for k in 0..n {
        let e = &row.edges[(start + k) % n];
        total += e.length_mm;
        if e.to == to {
            return Some(total);
        }
    }
    None
}

pub fn build(
    d: &Draft,
    ev: &Evaluated,
    identity: &Identity,
    tol: &ToleranceProfile,
) -> Result<(PatternProject, DraftReport), DraftError> {
    if d.status != STATUS_INTERNAL_PROTOTYPE {
        return Err(DraftError::Status(format!(
            "status '{}' is not accepted: only '{STATUS_INTERNAL_PROTOTYPE}' drafts can be evaluated until the Phase 2 pack approval path exists",
            d.status
        )));
    }
    let mut ids = DeterministicIdSource::new(&format!("pattern-draft:{}:{}", d.name, d.version));
    let actor = ActorId::generate(&mut ids);
    let provenance = Provenance {
        source: ProvenanceSource::ManualDrafting,
        created_by: actor,
        engine_version: ENGINE_VERSION.into(),
        input_revisions: vec![],
        // Reuses the existing production-blocking label so every downstream gate
        // (approval, production report, release) refuses this output (D-0020).
        restriction_labels: vec![RestrictionLabel::SyntheticNotForProduction],
    };
    let material = MaterialId::generate(&mut ids);
    let points: BTreeMap<String, V2> = ev.points.iter().cloned().collect();
    let mut pieces = Vec::new();
    let mut open_items = Vec::new();
    let mut offset_error = 0.0_f64;
    for def in &ev.pieces {
        let bp = build_piece(
            &mut ids,
            &points,
            def,
            material,
            &provenance,
            &d.sources,
            tol,
        )?;
        open_items.extend(bp.open_items);
        offset_error = offset_error.max(bp.offset_error);
        pieces.push(bp.piece);
    }
    let tenant = identity
        .tenant
        .unwrap_or_else(|| TenantId::generate(&mut ids));
    let project_id = identity
        .project
        .unwrap_or_else(|| ProjectId::generate(&mut ids));
    let revision_id = identity
        .revision
        .unwrap_or_else(|| RevisionId::generate(&mut ids));
    let mut project = PatternProject {
        project_id,
        schema_version: CGDM_SCHEMA_VERSION.into(),
        tenant_id: tenant,
        revision_id,
        parent_revision_id: None,
        status: LifecycleStatus::Working,
        name: format!(
            "{} v{} — INTERNAL PROTOTYPE, NOT FOR PRODUCTION",
            d.name, d.version
        ),
        garment_models: vec![GarmentModel {
            model_id: ModelId::generate(&mut ids),
            style_code: d.name.clone(),
            garment_family: d.garment.clone(),
            base_size: "draft_inputs".into(),
            piece_ids: pieces.iter().map(|p| p.piece_id).collect(),
        }],
        materials: vec![MaterialDefinition {
            material_id: material,
            code: "self_fabric".into(),
            name: "Self fabric".into(),
        }],
        pieces,
        provenance,
        extensions: ExtensionMap::default(),
    };
    project.normalise();
    project
        .check_integrity()
        .map_err(|e| DraftError::Reference {
            line: 0,
            message: e.to_string(),
        })?;
    let validation = validate_project(&project, tol);
    if !validation.passes(ValidationLevel::Reviewable) {
        let mut rules: Vec<&str> = validation
            .findings
            .iter()
            .filter(|f| f.blocks.is_some_and(|b| b <= ValidationLevel::Reviewable))
            .map(|f| f.rule_id)
            .collect();
        rules.sort_unstable();
        rules.dedup();
        return Err(DraftError::Geometry(format!(
            "the drafted pieces are not reviewable: {}",
            rules.join(", ")
        )));
    }
    let mut rows = Vec::new();
    for def in &ev.pieces {
        let p = project
            .pieces
            .iter()
            .find(|p| p.piece_code == def.code)
            .expect("built above");
        rows.push(piece_row(p, tol)?);
    }
    let mut measures = Vec::new();
    for (line, code, piece, from, to) in &ev.measures {
        let row = rows
            .iter()
            .find(|r| &r.code == piece)
            .ok_or_else(|| DraftError::Reference {
                line: *line,
                message: format!("measure '{code}': unknown piece '{piece}'"),
            })?;
        let len = measure(row, from, to).ok_or_else(|| DraftError::Reference {
            line: *line,
            message: format!(
                "measure '{code}': '{from}' and '{to}' are not both on the outline of '{piece}'"
            ),
        })?;
        measures.push(MeasureRow {
            code: code.clone(),
            piece: piece.clone(),
            from: from.clone(),
            to: to.clone(),
            length_mm: len,
        });
    }
    let report = DraftReport {
        schema_version: REPORT_SCHEMA,
        engine_version: ENGINE_VERSION,
        draft: d.name.clone(),
        draft_version: d.version,
        garment: d.garment.clone(),
        status: d.status.clone(),
        notice: PROTOTYPE_NOTICE,
        sources: d.sources.clone(),
        points: ev
            .points
            .iter()
            .map(|(n, p)| PointRow {
                name: n.clone(),
                x_mm: p.x,
                y_mm: p.y,
            })
            .collect(),
        pieces: rows,
        measures,
        allowance_offset_max_error_mm: offset_error,
        open_items,
        validation_level: validation.achieved_level,
        validation_findings: validation.findings.iter().map(|f| f.rule_id).collect(),
    };
    Ok((project, report))
}
