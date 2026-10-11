//! Picking, snapping and the inspector projection (P1-042; M1-E1).
//!
//! All distances are model millimetres; the caller converts its pixel
//! aperture with `Viewport::px_to_mm`, so hit-testing is zoom-independent.
//! Results are deterministic: ties break by kind priority, then distance, then
//! stable ID order.

use pattern_domain::{
    AnchorKind, MirrorPolicy, PatternPiece, PatternProject, SegmentGeometry, SegmentRole,
    ToleranceProfile,
};
use pattern_geometry::loops::{flatten_loop, loop_curves, loop_length, polygon_signed_area};
use pattern_geometry::{Curve, V2};
use pattern_validation::{validate_project, Severity};
use serde::{Deserialize, Serialize};

/// Hard ceiling on the pick/snap aperture (hostile or runaway input).
pub const MAX_APERTURE_MM: f64 = 1.0e4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionMode {
    Piece,
    Segment,
    Anchor,
}

/// What a selection or snap refers to. IDs only — never coordinates as identity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Target {
    Piece {
        piece_id: String,
    },
    Segment {
        piece_id: String,
        segment_id: String,
    },
    Anchor {
        piece_id: String,
        anchor_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub target: Target,
    pub distance_mm: f64,
}

fn segment_curves(
    piece: &PatternPiece,
) -> impl Iterator<Item = (&pattern_domain::CurveSegment, Curve)> {
    piece
        .segments
        .iter()
        .filter_map(move |s| Curve::from_segment(piece, s).ok().map(|c| (s, c)))
}

/// Even-odd point-in-polygon on the flattened sew perimeter.
fn inside(poly: &[V2], p: V2) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            c = !c;
        }
    }
    c
}

fn bad(p: V2, aperture_mm: f64) -> bool {
    !p.is_finite() || !aperture_mm.is_finite() || !(0.0..=MAX_APERTURE_MM).contains(&aperture_mm)
}

/// Pick the closest object of `mode` within `aperture_mm` of `p`.
pub fn pick(
    project: &PatternProject,
    tol: &ToleranceProfile,
    p: V2,
    aperture_mm: f64,
    mode: SelectionMode,
) -> Option<Hit> {
    if bad(p, aperture_mm) {
        return None;
    }
    let mut best: Option<(f64, String, Target)> = None;
    let mut offer = |d: f64, key: String, t: Target| {
        if d <= aperture_mm
            && best
                .as_ref()
                .is_none_or(|(bd, bk, _)| (d, &key) < (*bd, bk))
        {
            best = Some((d, key, t));
        }
    };
    for piece in &project.pieces {
        let pid = piece.piece_id.to_string();
        match mode {
            SelectionMode::Anchor => {
                for a in &piece.anchors {
                    let d = (V2::from(a.position) - p).norm();
                    let aid = a.anchor_id.to_string();
                    offer(
                        d,
                        aid.clone(),
                        Target::Anchor {
                            piece_id: pid.clone(),
                            anchor_id: aid,
                        },
                    );
                }
            }
            SelectionMode::Segment => {
                for (s, c) in segment_curves(piece) {
                    if let Ok((_, d)) = c.nearest(p, tol) {
                        let sid = s.segment_id.to_string();
                        offer(
                            d,
                            sid.clone(),
                            Target::Segment {
                                piece_id: pid.clone(),
                                segment_id: sid,
                            },
                        );
                    }
                }
            }
            SelectionMode::Piece => {
                let Ok(curves) = loop_curves(piece, &piece.sew_perimeter) else {
                    continue;
                };
                let poly = flatten_loop(&curves, tol);
                // Inside counts as distance 0; ties between nested pieces go to the smaller one.
                let d = if poly.len() >= 3 && inside(&poly, p) {
                    0.0
                } else {
                    curves
                        .iter()
                        .filter_map(|(_, c)| c.nearest(p, tol).ok().map(|(_, d)| d))
                        .fold(f64::INFINITY, f64::min)
                };
                let area = polygon_signed_area(&poly).abs();
                offer(
                    d,
                    format!("{area:020.6}{pid}"),
                    Target::Piece { piece_id: pid },
                );
            }
        }
    }
    best.map(|(distance_mm, _, target)| Hit {
        target,
        distance_mm,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapKind {
    /// Highest priority: a vertex anchor (segment endpoint).
    Endpoint,
    /// A named/semantic anchor (e.g. a POM station).
    SemanticAnchor,
    Midpoint,
    /// Closest point on a segment.
    Nearest,
    /// Grid intersection (spacing supplied by the UI).
    Grid,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapRequest {
    pub point: [f64; 2],
    pub aperture_mm: f64,
    pub kinds: Vec<SnapKind>,
    #[serde(default)]
    pub grid_mm: Option<f64>,
    /// Anchor being dragged: never snap to itself.
    #[serde(default)]
    pub exclude_anchor_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Snap {
    pub kind: SnapKind,
    pub point: [f64; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    pub distance_mm: f64,
}

/// Best snap: highest-priority kind within the aperture, then closest.
pub fn snap(project: &PatternProject, tol: &ToleranceProfile, req: &SnapRequest) -> Option<Snap> {
    let p = V2::new(req.point[0], req.point[1]);
    if bad(p, req.aperture_mm) {
        return None;
    }
    let want = |k| req.kinds.contains(&k);
    let mut cands: Vec<(SnapKind, f64, String, V2, Option<Target>)> = vec![];
    for piece in &project.pieces {
        let pid = piece.piece_id.to_string();
        for a in &piece.anchors {
            let aid = a.anchor_id.to_string();
            if req.exclude_anchor_id.as_deref() == Some(aid.as_str()) {
                continue;
            }
            let kind = match a.kind {
                AnchorKind::Vertex => SnapKind::Endpoint,
                AnchorKind::NamedPoint => SnapKind::SemanticAnchor,
            };
            if want(kind) {
                let q = V2::from(a.position);
                cands.push((
                    kind,
                    (q - p).norm(),
                    aid.clone(),
                    q,
                    Some(Target::Anchor {
                        piece_id: pid.clone(),
                        anchor_id: aid,
                    }),
                ));
            }
        }
        for (s, c) in segment_curves(piece) {
            // Segments touching the dragged anchor would snap to themselves.
            let touches = req
                .exclude_anchor_id
                .as_deref()
                .is_some_and(|x| s.start_anchor.to_string() == x || s.end_anchor.to_string() == x);
            if touches {
                continue;
            }
            let sid = s.segment_id.to_string();
            let target = Some(Target::Segment {
                piece_id: pid.clone(),
                segment_id: sid.clone(),
            });
            if want(SnapKind::Midpoint) {
                if let Some(m) = c
                    .length(tol)
                    .ok()
                    .and_then(|l| c.param_at_length(l / 2.0, tol).ok())
                    .and_then(|t| c.eval(t).ok())
                {
                    cands.push((
                        SnapKind::Midpoint,
                        (m - p).norm(),
                        sid.clone(),
                        m,
                        target.clone(),
                    ));
                }
            }
            if want(SnapKind::Nearest) {
                if let Ok((t, d)) = c.nearest(p, tol) {
                    if let Ok(q) = c.eval(t) {
                        cands.push((SnapKind::Nearest, d, sid, q, target));
                    }
                }
            }
        }
    }
    if want(SnapKind::Grid) {
        if let Some(g) = req.grid_mm.filter(|g| g.is_finite() && *g > 0.0) {
            let q = V2::new((p.x / g).round() * g, (p.y / g).round() * g);
            cands.push((SnapKind::Grid, (q - p).norm(), String::new(), q, None));
        }
    }
    cands
        .into_iter()
        .filter(|c| c.1 <= req.aperture_mm)
        .min_by(|a, b| {
            (a.0, a.1, &a.2)
                .partial_cmp(&(b.0, b.1, &b.2))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(kind, d, _, q, target)| Snap {
            kind,
            point: [q.x, q.y],
            target,
            distance_mm: d,
        })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InspectorFinding {
    pub rule_id: &'static str,
    pub severity: Severity,
    pub message: String,
    pub operator_action: &'static str,
}

/// Read-only numeric/semantic properties for the selection inspector.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Inspector {
    Piece {
        piece_id: String,
        name: String,
        piece_code: String,
        cut_quantity: u16,
        mirror_policy: MirrorPolicy,
        anchor_count: usize,
        segment_count: usize,
        perimeter_length_mm: Option<f64>,
        area_mm2: Option<f64>,
        findings: Vec<InspectorFinding>,
    },
    Segment {
        piece_id: String,
        segment_id: String,
        role: SegmentRole,
        geometry: &'static str,
        on_perimeter: bool,
        length_mm: Option<f64>,
        start: [f64; 2],
        end: [f64; 2],
        findings: Vec<InspectorFinding>,
    },
    Anchor {
        piece_id: String,
        anchor_id: String,
        anchor_kind: AnchorKind,
        semantic_code: Option<String>,
        x_mm: f64,
        y_mm: f64,
        connected_segments: Vec<String>,
        findings: Vec<InspectorFinding>,
    },
}

/// Inspector projection for `target`, with validation findings that mention it.
pub fn inspect(
    project: &PatternProject,
    tol: &ToleranceProfile,
    target: &Target,
) -> Option<Inspector> {
    let report = validate_project(project, tol);
    let findings_for = |piece: &str, id: Option<&str>| -> Vec<InspectorFinding> {
        report
            .findings
            .iter()
            .filter(|f| match id {
                None => f.piece_id.as_deref() == Some(piece),
                Some(i) => f.affected_ids.iter().any(|a| a == i),
            })
            .map(|f| InspectorFinding {
                rule_id: f.rule_id,
                severity: f.severity,
                message: f.message.clone(),
                operator_action: f.operator_action,
            })
            .collect()
    };
    let piece_of = |pid: &str| {
        project
            .pieces
            .iter()
            .find(|p| p.piece_id.to_string() == pid)
    };
    match target {
        Target::Piece { piece_id } => {
            let piece = piece_of(piece_id)?;
            let area = loop_curves(piece, &piece.sew_perimeter)
                .ok()
                .map(|c| polygon_signed_area(&flatten_loop(&c, tol)).abs());
            Some(Inspector::Piece {
                piece_id: piece_id.clone(),
                name: piece.name.clone(),
                piece_code: piece.piece_code.clone(),
                cut_quantity: piece.cut_quantity,
                mirror_policy: piece.mirror_policy,
                anchor_count: piece.anchors.len(),
                segment_count: piece.segments.len(),
                perimeter_length_mm: loop_length(piece, &piece.sew_perimeter, tol).ok(),
                area_mm2: area,
                findings: findings_for(piece_id, None),
            })
        }
        Target::Segment {
            piece_id,
            segment_id,
        } => {
            let piece = piece_of(piece_id)?;
            let seg = piece
                .segments
                .iter()
                .find(|s| s.segment_id.to_string() == *segment_id)?;
            let curve = Curve::from_segment(piece, seg).ok()?;
            Some(Inspector::Segment {
                piece_id: piece_id.clone(),
                segment_id: segment_id.clone(),
                role: seg.role,
                geometry: match seg.geometry {
                    SegmentGeometry::Line => "line",
                    SegmentGeometry::CubicBezier { .. } => "cubic_bezier",
                },
                on_perimeter: piece.sew_perimeter.segment_ids.contains(&seg.segment_id),
                length_mm: curve.length(tol).ok(),
                start: [curve.start().x, curve.start().y],
                end: [curve.end().x, curve.end().y],
                findings: findings_for(piece_id, Some(segment_id)),
            })
        }
        Target::Anchor {
            piece_id,
            anchor_id,
        } => {
            let piece = piece_of(piece_id)?;
            let a = piece
                .anchors
                .iter()
                .find(|a| a.anchor_id.to_string() == *anchor_id)?;
            Some(Inspector::Anchor {
                piece_id: piece_id.clone(),
                anchor_id: anchor_id.clone(),
                anchor_kind: a.kind,
                semantic_code: a.semantic_code.clone(),
                x_mm: a.position.x(),
                y_mm: a.position.y(),
                connected_segments: piece
                    .segments
                    .iter()
                    .filter(|s| s.start_anchor == a.anchor_id || s.end_anchor == a.anchor_id)
                    .map(|s| s.segment_id.to_string())
                    .collect(),
                findings: findings_for(piece_id, Some(anchor_id)),
            })
        }
    }
}
