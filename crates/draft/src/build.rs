//! Turn an evaluated draft into a CGDM project plus a geometry-only report.

use crate::eval::{axis_vec, env_from, Evaluated};
use crate::lang::{Dir, Draft, Edge, GrainPolicy, Mirror, PieceDef};
use crate::DraftError;
use pattern_domain::*;
use pattern_geometry::loops::loop_signed_area;
use pattern_geometry::{Curve, V2};
use pattern_validation::{validate_project, ValidationLevel};
use serde::Serialize;
use std::collections::BTreeMap;

pub const REPORT_SCHEMA: &str = "pattern-draft-report/0.1";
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
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PieceRow {
    pub code: String,
    pub name: String,
    pub perimeter_mm: f64,
    pub area_mm2: f64,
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
    for (l, e) in &def.outline {
        match e {
            Edge::Line(a, c) => {
                loop_ids.push(b.segment(*l, a, c, SegmentRole::Perimeter, SegmentGeometry::Line)?)
            }
            Edge::Curve {
                points: names,
                start,
                end,
            } => {
                let pts: Vec<V2> = names
                    .iter()
                    .map(|n| {
                        points
                            .get(n)
                            .copied()
                            .ok_or_else(|| rerr(*l, format!("point '{n}' is not defined")))
                    })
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
                    let geometry = SegmentGeometry::CubicBezier {
                        control_1: pt(*l, pts[i] + tg[i] * h)?,
                        control_2: pt(*l, pts[i + 1] - tg[i + 1] * h)?,
                    };
                    loop_ids.push(b.segment(
                        *l,
                        &names[i],
                        &names[i + 1],
                        SegmentRole::Perimeter,
                        geometry,
                    )?);
                }
            }
        }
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
    for (code, a, c) in &def.darts {
        let sid = b.segment(line, a, c, SegmentRole::Internal, SegmentGeometry::Line)?;
        let mut attributes = BTreeMap::new();
        attributes.insert(
            "width_status".into(),
            AttributeValue::Text("SME_REQUIRED".into()),
        );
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
        open_items.push(format!(
            "{}: dart '{code}' is drawn as its centre line only; the dart width is not given by the draft (SME_REQUIRED)",
            def.code
        ));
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
    Ok(BuiltPiece { piece, open_items })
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
        });
    }
    let area = loop_signed_area(piece, &piece.sew_perimeter, tol)
        .map_err(|e| DraftError::Evaluation {
            line: 0,
            message: e.to_string(),
        })?
        .abs();
    Ok(PieceRow {
        code: piece.piece_code.clone(),
        name: piece.name.clone(),
        perimeter_mm: perimeter,
        area_mm2: area,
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
        open_items,
        validation_level: validation.achieved_level,
        validation_findings: validation.findings.iter().map(|f| f.rule_id).collect(),
    };
    Ok((project, report))
}
