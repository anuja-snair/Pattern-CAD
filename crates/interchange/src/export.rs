//! Profile-based DXF export with pre-export loss report and semantic
//! round-trip verification (P1-050; M1-053, M1-054).

use crate::dxf::{parse, DxfLimits};
use crate::inspect::{inspect, Grouping, ImportPolicy, InspectionReport};
use crate::neutral::{NeutralDocument, NeutralEntity, XY};
use crate::profile::*;
use pattern_domain::{
    AnchorRef, FeatureKind, MirrorPolicy, PatternPiece, PatternProject, SegmentRole,
    ToleranceProfile,
};
use pattern_geometry::loops::{flatten_loop, loop_curves};
use pattern_geometry::offset::cut_line;
use pattern_geometry::{Curve, V2};
use pattern_validation::{validate_project, ValidationLevel};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fmt::Write as _;

pub const EXPORT_SCHEMA: &str = "interchange-export/0.1";
pub const ROUND_TRIP_SCHEMA: &str = "interchange-round-trip/0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LossClass {
    Exact,
    Transformed,
    Approximated,
    Unsupported,
    Ambiguous,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Loss {
    pub piece_code: String,
    pub feature: String,
    pub classification: LossClass,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ExportReport {
    pub schema_version: &'static str,
    pub profile: String,
    pub units: &'static str,
    pub source_project_id: String,
    pub source_revision_id: String,
    pub engine_version: &'static str,
    pub tolerance_profile: String,
    pub curve_approximation_mm: f64,
    pub piece_count: usize,
    pub restriction_labels: Vec<String>,
    pub losses: Vec<Loss>,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ExportError {
    #[error("the project is not a production candidate: {}", .0.join("; "))]
    NotProductionCandidate(Vec<String>),
    #[error("piece '{0}' cannot be exported: {1}")]
    Piece(String, String),
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

struct Writer {
    out: String,
}

impl Writer {
    fn pair(&mut self, code: i32, value: impl std::fmt::Display) {
        let _ = write!(self.out, "{code}\n{value}\n");
    }
    fn xy(&mut self, p: XY) {
        self.pair(10, p[0]);
        self.pair(20, p[1]);
        self.pair(30, 0.0);
    }
    fn polyline(&mut self, layer: &str, pts: &[XY], closed: bool) {
        self.pair(0, "POLYLINE");
        self.pair(8, layer);
        self.pair(66, 1);
        self.pair(70, i32::from(closed));
        self.xy([0.0, 0.0]);
        for p in pts {
            self.pair(0, "VERTEX");
            self.pair(8, layer);
            self.xy(*p);
        }
        self.pair(0, "SEQEND");
        self.pair(8, layer);
    }
    fn line(&mut self, layer: &str, a: XY, b: XY) {
        self.pair(0, "LINE");
        self.pair(8, layer);
        self.xy(a);
        self.pair(11, b[0]);
        self.pair(21, b[1]);
        self.pair(31, 0.0);
    }
    fn point(&mut self, layer: &str, p: XY) {
        self.pair(0, "POINT");
        self.pair(8, layer);
        self.xy(p);
    }
    fn text(&mut self, layer: &str, p: XY, height: f64, text: &str) {
        self.pair(0, "TEXT");
        self.pair(8, layer);
        self.xy(p);
        self.pair(40, height);
        self.pair(1, text);
    }
}

/// DXF values are single-line text: strip control characters; report changes.
fn clean(s: &str) -> (String, bool) {
    let c: String = s.chars().filter(|ch| !ch.is_control()).collect();
    let changed = c != s;
    (c, changed)
}

fn mirror(m: MirrorPolicy) -> &'static str {
    match m {
        MirrorPolicy::None => "none",
        MirrorPolicy::Pair => "pair",
        MirrorPolicy::OnFold => "on_fold",
    }
}

fn resolve(piece: &PatternPiece, r: &AnchorRef) -> Option<V2> {
    match r {
        AnchorRef::Anchor { anchor_id } => piece.anchor(*anchor_id).map(|a| V2::from(a.position)),
        AnchorRef::SegmentParameter { segment_id, t } => {
            let s = piece
                .segments
                .iter()
                .find(|s| s.segment_id == *segment_id)?;
            Curve::from_segment(piece, s).ok()?.eval(*t).ok()
        }
    }
}

/// Export a validated production candidate with `profile`.
pub fn export_dxf(
    project: &PatternProject,
    tol: &ToleranceProfile,
    profile: &Profile,
) -> Result<(Vec<u8>, ExportReport), ExportError> {
    let report = validate_project(project, tol);
    if !report.passes(ValidationLevel::ProductionCandidate) {
        return Err(ExportError::NotProductionCandidate(
            report
                .blocking(ValidationLevel::ProductionCandidate)
                .map(|f| format!("{}: {}", f.rule_id, f.message))
                .collect(),
        ));
    }
    let scale = 1.0 / profile.export_units.mm_per_unit();
    let to_units = |p: V2| -> XY { [p.x * scale, p.y * scale] };
    let mut losses = Vec::new();
    let mut w = Writer { out: String::new() };
    // HEADER
    w.pair(0, "SECTION");
    w.pair(2, "HEADER");
    w.pair(9, "$ACADVER");
    w.pair(1, "AC1009");
    w.pair(9, "$INSUNITS");
    w.pair(70, insunits_code(profile.export_units));
    w.pair(0, "ENDSEC");
    // BLOCKS
    w.pair(0, "SECTION");
    w.pair(2, "BLOCKS");
    let mut block_names = Vec::new();
    let mut used = BTreeSet::new();
    for piece in &project.pieces {
        let code = piece.piece_code.clone();
        let mut name = format!("PCAD_{}", code.to_ascii_uppercase());
        let mut n = 2;
        while !used.insert(name.clone()) {
            name = format!("PCAD_{}_{n}", code.to_ascii_uppercase());
            n += 1;
        }
        block_names.push(name.clone());
        w.pair(0, "BLOCK");
        w.pair(8, "0");
        w.pair(2, &name);
        w.pair(70, 0);
        w.xy([0.0, 0.0]);
        w.pair(3, &name);
        // Perimeter.
        let curves = loop_curves(piece, &piece.sew_perimeter)
            .map_err(|e| ExportError::Piece(code.clone(), e.to_string()))?;
        let curved = curves
            .iter()
            .filter(|(_, c)| matches!(c, Curve::Cubic(_)))
            .count();
        let poly: Vec<XY> = flatten_loop(&curves, tol)
            .into_iter()
            .map(to_units)
            .collect();
        w.polyline(profile.layer(LayerClass::Perimeter), &poly, true);
        losses.push(Loss {
            piece_code: code.clone(),
            feature: "perimeter".into(),
            classification: if curved > 0 {
                LossClass::Approximated
            } else {
                LossClass::Exact
            },
            detail: if curved > 0 {
                format!(
                    "{curved} Bézier segment(s) as polyline within {} mm",
                    tol.flattening_deviation_mm
                )
            } else {
                "straight segments exported exactly".into()
            },
        });
        // Derived cutting line (ADR-0003): geometry only; widths are not carried.
        if let Some(cut) =
            cut_line(piece, tol).map_err(|e| ExportError::Piece(code.clone(), e.to_string()))?
        {
            let pts: Vec<XY> = cut.into_iter().map(to_units).collect();
            w.polyline(profile.layer(LayerClass::Cut), &pts, true);
            losses.push(Loss {
                piece_code: code.clone(),
                feature: "cut_line".into(),
                classification: LossClass::Approximated,
                detail: format!(
                    "cutting line derived from seam allowances, as a polyline within {} mm; the allowance widths themselves are not written",
                    tol.flattening_deviation_mm
                ),
            });
        }
        // Internal lines (production); construction is never production output.
        let perimeter: BTreeSet<_> = piece.sew_perimeter.segment_ids.iter().collect();
        for seg in piece
            .segments
            .iter()
            .filter(|s| !perimeter.contains(&s.segment_id))
        {
            let c = Curve::from_segment(piece, seg)
                .map_err(|e| ExportError::Piece(code.clone(), e.to_string()))?;
            match seg.role {
                SegmentRole::Construction => losses.push(Loss {
                    piece_code: code.clone(),
                    feature: format!("segment {}", seg.segment_id),
                    classification: LossClass::Unsupported,
                    detail: "construction geometry is not production output".into(),
                }),
                _ => {
                    let pts: Vec<XY> = c.flatten(tol).into_iter().map(to_units).collect();
                    w.polyline(profile.layer(LayerClass::Internal), &pts, false);
                    if matches!(c, Curve::Cubic(_)) {
                        losses.push(Loss {
                            piece_code: code.clone(),
                            feature: format!("internal line {}", seg.segment_id),
                            classification: LossClass::Approximated,
                            detail: format!(
                                "Bézier as polyline within {} mm",
                                tol.flattening_deviation_mm
                            ),
                        });
                    }
                }
            }
        }
        // Grain.
        w.line(
            profile.layer(LayerClass::Grain),
            to_units(V2::from(piece.grain.start)),
            to_units(V2::from(piece.grain.end)),
        );
        // Point features.
        for f in &piece.features {
            let layer = match f.kind {
                FeatureKind::Notch => Some(profile.layer(LayerClass::Notch)),
                FeatureKind::Drill => Some(profile.layer(LayerClass::Drill)),
                FeatureKind::InternalLine | FeatureKind::Dart if !f.segment_ids.is_empty() => None, // exported as lines
                _ => {
                    losses.push(Loss {
                        piece_code: code.clone(),
                        feature: format!("{:?} {}", f.kind, f.semantic_code),
                        classification: LossClass::Unsupported,
                        detail: format!(
                            "{} has no {} representation",
                            f.semantic_code,
                            profile.reference()
                        ),
                    });
                    None
                }
            };
            if let Some(layer) = layer {
                match resolve(piece, &f.anchor) {
                    Some(p) => w.point(layer, to_units(p)),
                    None => losses.push(Loss {
                        piece_code: code.clone(),
                        feature: f.semantic_code.clone(),
                        classification: LossClass::Ambiguous,
                        detail: "feature position could not be resolved".into(),
                    }),
                }
                if !f.attributes.is_empty() {
                    losses.push(Loss {
                        piece_code: code.clone(),
                        feature: f.semantic_code.clone(),
                        classification: LossClass::Unsupported,
                        detail: "feature attributes are not written by this profile".into(),
                    });
                }
            }
        }
        // Metadata.
        let at = to_units(V2::from(piece.grain.start));
        let text_layer = profile.layer(LayerClass::Annotation);
        let (pname, pchanged) = clean(&piece.name);
        if pchanged {
            losses.push(Loss {
                piece_code: code.clone(),
                feature: "piece name".into(),
                classification: LossClass::Transformed,
                detail: "control characters removed".into(),
            });
        }
        let material = project
            .materials
            .iter()
            .find(|m| m.material_id == piece.material_ref)
            .map_or_else(|| piece.material_ref.to_string(), |m| m.code.clone());
        for (k, val) in [
            (KEY_PIECE_ID, piece.piece_id.to_string()),
            (KEY_PIECE_NAME, pname),
            (KEY_PIECE_CODE, code.clone()),
            (KEY_CUT_QUANTITY, piece.cut_quantity.to_string()),
            (KEY_MATERIAL, material),
            (KEY_MIRROR, mirror(piece.mirror_policy).into()),
        ] {
            w.text(text_layer, at, 5.0 * scale, &format!("{k}:{val}"));
        }
        for a in &piece.annotations {
            let (t, changed) = clean(&format!("{}={}", a.key, a.value));
            if let Some(p) = resolve(piece, &a.placement) {
                w.text(
                    text_layer,
                    to_units(p),
                    5.0 * scale,
                    &format!("{KEY_ANNOTATION}:{t}"),
                );
            }
            if changed {
                losses.push(Loss {
                    piece_code: code.clone(),
                    feature: format!("annotation {}", a.key),
                    classification: LossClass::Transformed,
                    detail: "control characters removed".into(),
                });
            }
        }
        if !piece.extensions.is_empty() {
            losses.push(Loss {
                piece_code: code.clone(),
                feature: "extensions".into(),
                classification: LossClass::Unsupported,
                detail: "extension data is not written to DXF".into(),
            });
        }
        losses.push(Loss {
            piece_code: code.clone(),
            feature: "anchor identities".into(),
            classification: LossClass::Unsupported,
            detail:
                "anchor IDs and semantic codes are not represented in DXF; .pattx stays canonical"
                    .into(),
        });
        w.pair(0, "ENDBLK");
        w.pair(8, "0");
    }
    w.pair(0, "ENDSEC");
    // ENTITIES: one INSERT per piece at the origin (pieces keep model positions).
    w.pair(0, "SECTION");
    w.pair(2, "ENTITIES");
    for name in &block_names {
        w.pair(0, "INSERT");
        w.pair(8, "0");
        w.pair(2, name);
        w.xy([0.0, 0.0]);
    }
    w.pair(0, "ENDSEC");
    w.pair(0, "EOF");
    let bytes = w.out.into_bytes();
    let report = ExportReport {
        schema_version: EXPORT_SCHEMA,
        profile: profile.reference(),
        units: "mm",
        source_project_id: project.project_id.to_string(),
        source_revision_id: project.revision_id.to_string(),
        engine_version: pattern_validation::ENGINE_VERSION,
        tolerance_profile: format!("{}@{}", tol.profile_id, tol.version),
        curve_approximation_mm: tol.flattening_deviation_mm,
        piece_count: project.pieces.len(),
        restriction_labels: project
            .provenance
            .restriction_labels
            .iter()
            .map(ToString::to_string)
            .collect(),
        losses,
        sha256: sha256_hex(&bytes),
    };
    Ok((bytes, report))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    pub piece_code: String,
    pub check: &'static str,
    pub expected: String,
    pub actual: String,
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RoundTripReport {
    pub schema_version: &'static str,
    pub export: ExportReport,
    pub inspection: InspectionReport,
    pub checks: Vec<Check>,
    /// Informational: CGDM perimeter length minus re-read DXF polyline length (mm).
    pub perimeter_length_delta_mm: Vec<(String, f64)>,
    pub passed: bool,
}

/// Export, reparse the emitted bytes and compare semantics (M1-053, M1-054).
pub fn round_trip(
    project: &PatternProject,
    tol: &ToleranceProfile,
    profile: &Profile,
) -> Result<(Vec<u8>, RoundTripReport), ExportError> {
    let (bytes, export) = export_dxf(project, tol, profile)?;
    let doc: NeutralDocument = parse(&bytes, &DxfLimits::default())
        .map_err(|e| ExportError::Piece("<file>".into(), format!("re-read failed: {e}")))?;
    let inspection = inspect(
        &doc,
        ImportPolicy {
            units: None,
            grouping: Grouping::ByBlock,
        },
        profile,
    );
    let mut checks = Vec::new();
    let mut deltas = Vec::new();
    let mut add = |piece: &str, check: &'static str, expected: String, actual: String| {
        let ok = expected == actual;
        checks.push(Check {
            piece_code: piece.into(),
            check,
            expected,
            actual,
            ok,
        });
    };
    add(
        "*",
        "units",
        format!("{:?}", profile.export_units),
        inspection
            .units
            .resolved
            .map_or_else(|| "none".into(), |u| format!("{u:?}")),
    );
    add(
        "*",
        "piece_count",
        project.pieces.len().to_string(),
        inspection.pieces.len().to_string(),
    );
    add(
        "*",
        "importable",
        "true".into(),
        inspection.importable.to_string(),
    );
    for piece in &project.pieces {
        let code = piece.piece_code.as_str();
        let got = inspection
            .pieces
            .iter()
            .find(|p| p.piece_id.as_deref() == Some(piece.piece_id.to_string().as_str()));
        let s = |o: Option<&String>| o.cloned().unwrap_or_else(|| "<missing>".into());
        let Some(g) = got else {
            add(code, "piece_present", "present".into(), "missing".into());
            continue;
        };
        add(code, "piece_name", clean(&piece.name).0, s(g.name.as_ref()));
        add(
            code,
            "piece_code",
            piece.piece_code.clone(),
            s(g.code.as_ref()),
        );
        add(
            code,
            "cut_quantity",
            piece.cut_quantity.to_string(),
            s(g.cut_quantity.as_ref()),
        );
        add(
            code,
            "mirror",
            mirror(piece.mirror_policy).into(),
            s(g.mirror.as_ref()),
        );
        let notches = piece
            .features
            .iter()
            .filter(|f| f.kind == FeatureKind::Notch)
            .count();
        let drills = piece
            .features
            .iter()
            .filter(|f| f.kind == FeatureKind::Drill)
            .count();
        add(
            code,
            "notches",
            notches.to_string(),
            g.counts.notch.to_string(),
        );
        add(
            code,
            "drills",
            drills.to_string(),
            g.counts.drill.to_string(),
        );
        add(code, "grain", "1".into(), g.counts.grain.to_string());
        if !piece.seam_allowances.is_empty() || g.counts.cut > 0 {
            add(
                code,
                "cut_line",
                usize::from(!piece.seam_allowances.is_empty()).to_string(),
                g.counts.cut.to_string(),
            );
        }
        let internal = piece
            .segments
            .iter()
            .filter(|s| {
                s.role != SegmentRole::Construction
                    && !piece.sew_perimeter.segment_ids.contains(&s.segment_id)
            })
            .count();
        add(
            code,
            "internal_lines",
            internal.to_string(),
            g.counts.internal.to_string(),
        );
        let closed = g.perimeter.as_ref().is_some_and(|p| p.closed);
        add(code, "perimeter_closed", "true".into(), closed.to_string());
        if let (Ok(curves), Some(p)) = (loop_curves(piece, &piece.sew_perimeter), &g.perimeter) {
            let scale = 1.0 / profile.export_units.mm_per_unit();
            let expected: Vec<XY> = flatten_loop(&curves, tol)
                .into_iter()
                .map(|q| [q.x * scale, q.y * scale])
                .collect();
            add(
                code,
                "perimeter_vertices",
                expected.len().to_string(),
                p.vertex_count.to_string(),
            );
            // Shortest round-trip decimal text: re-read coordinates must be bit-identical.
            let reread = doc.blocks.iter().find(|b| b.name == g.block).and_then(|b| {
                b.entities.iter().find_map(|e| match e {
                    NeutralEntity::Polyline { layer, points, .. }
                        if profile.classify(layer) == Some(LayerClass::Perimeter) =>
                    {
                        Some(points.clone())
                    }
                    _ => None,
                })
            });
            add(
                code,
                "perimeter_points_exact",
                "true".into(),
                reread.is_some_and(|r| r == expected).to_string(),
            );
            if let (Ok(true_len), Some(read_len)) = (
                pattern_geometry::loops::loop_length(piece, &piece.sew_perimeter, tol),
                p.length_mm,
            ) {
                deltas.push((code.to_string(), true_len - read_len));
            }
        }
    }
    let passed = checks.iter().all(|c| c.ok);
    Ok((
        bytes,
        RoundTripReport {
            schema_version: ROUND_TRIP_SCHEMA,
            export,
            inspection,
            checks,
            perimeter_length_delta_mm: deltas,
            passed,
        },
    ))
}
