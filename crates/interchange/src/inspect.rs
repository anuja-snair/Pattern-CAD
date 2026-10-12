//! Pattern Interchange Inspector (P1-049; M1-052): classify a neutral document
//! under an explicit policy and report every ambiguity instead of guessing.

use crate::neutral::*;
use crate::profile::*;
use pattern_domain::units::boundary::LengthUnit;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const INSPECTION_SCHEMA: &str = "interchange-inspection/0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Grouping {
    /// Each inserted BLOCK is one piece; loose entities are an ambiguity.
    ByBlock,
}

/// Import decisions the operator must make explicitly (M1-052: "never guess
/// units or piece grouping without an explicit, visible policy").
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportPolicy {
    /// Units chosen by the operator. `None` = only accept units the file declares.
    pub units: Option<LengthUnit>,
    pub grouping: Grouping,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UnitsResolution {
    pub resolved: Option<LengthUnit>,
    /// `explicit`, `header` or `unresolved`.
    pub source: &'static str,
    pub header_insunits: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ambiguity {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub piece: Option<String>,
    pub detail: String,
    /// Blocking ambiguities prevent import until resolved.
    pub blocking: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Counts {
    pub internal: usize,
    pub grain: usize,
    pub notch: usize,
    pub drill: usize,
    pub text: usize,
    /// Closed cutting-line polylines (`PCAD_CUT`); absent when zero.
    #[serde(skip_serializing_if = "is_zero")]
    pub cut: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PerimeterInfo {
    pub closed: bool,
    pub vertex_count: usize,
    pub has_arcs: bool,
    /// Polyline length in millimetres, only when units are resolved.
    pub length_mm: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CandidatePiece {
    pub block: String,
    pub name: Option<String>,
    pub code: Option<String>,
    pub cut_quantity: Option<String>,
    pub material: Option<String>,
    pub mirror: Option<String>,
    pub piece_id: Option<String>,
    pub inserts: usize,
    pub perimeter: Option<PerimeterInfo>,
    pub counts: Counts,
    pub annotations: Vec<String>,
    pub unclassified_layers: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InspectionReport {
    pub schema_version: &'static str,
    pub profile: String,
    pub policy: ImportPolicy,
    pub units: UnitsResolution,
    pub pieces: Vec<CandidatePiece>,
    pub ambiguities: Vec<Ambiguity>,
    pub unsupported_entities: BTreeMap<String, usize>,
    pub warnings: Vec<String>,
    /// True when no ambiguity blocks a user-confirmed import.
    pub importable: bool,
}

fn polyline_len(points: &[XY], closed: bool) -> f64 {
    let mut s = 0.0;
    for w in points.windows(2) {
        s += ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
    }
    if closed && points.len() > 2 {
        let (a, b) = (points[points.len() - 1], points[0]);
        s += ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    }
    s
}

fn resolve_units(
    doc: &NeutralDocument,
    policy: &ImportPolicy,
    amb: &mut Vec<Ambiguity>,
) -> UnitsResolution {
    let header = doc.header.insunits.and_then(unit_from_insunits);
    match (policy.units, header) {
        (Some(u), Some(h)) if u != h => {
            amb.push(Ambiguity {
                code: "units_conflict",
                piece: None,
                detail: format!("operator chose {u:?} but the file declares {h:?}; the operator's choice is used"),
                blocking: false,
            });
            UnitsResolution {
                resolved: Some(u),
                source: "explicit",
                header_insunits: doc.header.insunits,
            }
        }
        (Some(u), _) => UnitsResolution {
            resolved: Some(u),
            source: "explicit",
            header_insunits: doc.header.insunits,
        },
        (None, Some(h)) => UnitsResolution {
            resolved: Some(h),
            source: "header",
            header_insunits: doc.header.insunits,
        },
        (None, None) => {
            amb.push(Ambiguity {
                code: "units_unresolved",
                piece: None,
                detail: match doc.header.insunits {
                    Some(c) => format!(
                        "$INSUNITS = {c} is not a supported length unit; choose units explicitly"
                    ),
                    None => "the file declares no units; choose units explicitly".into(),
                },
                blocking: true,
            });
            UnitsResolution {
                resolved: None,
                source: "unresolved",
                header_insunits: doc.header.insunits,
            }
        }
    }
}

fn meta(text: &str) -> Option<(&str, &str)> {
    let (k, v) = text.split_once(':')?;
    Some((k.trim(), v.trim()))
}

/// Inspect `doc` under `policy` and `profile`.
pub fn inspect(doc: &NeutralDocument, policy: ImportPolicy, profile: &Profile) -> InspectionReport {
    let mut amb = Vec::new();
    let units = resolve_units(doc, &policy, &mut amb);
    let scale = units.resolved.map(LengthUnit::mm_per_unit);

    let mut insert_count: BTreeMap<&str, usize> = BTreeMap::new();
    let mut loose = 0usize;
    for e in &doc.entities {
        match e {
            NeutralEntity::Insert {
                block,
                scale: s,
                rotation_deg,
                ..
            } => {
                *insert_count.entry(block.as_str()).or_insert(0) += 1;
                // Exactly the identity transform is accepted; anything else is reported.
                #[allow(clippy::float_cmp)]
                let transformed = s != &[1.0, 1.0] || *rotation_deg != 0.0;
                if transformed {
                    amb.push(Ambiguity {
                        code: "transformed_insert",
                        piece: Some(block.clone()),
                        detail: "scaled or rotated block inserts are not supported in Phase 1"
                            .into(),
                        blocking: true,
                    });
                }
            }
            _ => loose += 1,
        }
    }
    if loose > 0 {
        amb.push(Ambiguity {
            code: "loose_entities",
            piece: None,
            detail: format!(
                "{loose} entities outside blocks cannot be grouped into pieces by block"
            ),
            blocking: true,
        });
    }

    let mut pieces = Vec::new();
    for b in &doc.blocks {
        let inserts = insert_count.get(b.name.as_str()).copied().unwrap_or(0);
        if inserts == 0 || b.name.starts_with('*') {
            continue; // unused or anonymous/system blocks are not pieces
        }
        let mut p = CandidatePiece {
            block: b.name.clone(),
            name: None,
            code: None,
            cut_quantity: None,
            material: None,
            mirror: None,
            piece_id: None,
            inserts,
            perimeter: None,
            counts: Counts::default(),
            annotations: vec![],
            unclassified_layers: BTreeMap::new(),
        };
        let mut perimeters = 0;
        for e in &b.entities {
            match (profile.classify(e.layer()), e) {
                (
                    Some(LayerClass::Perimeter),
                    NeutralEntity::Polyline {
                        points,
                        bulges,
                        closed,
                        ..
                    },
                ) => {
                    perimeters += 1;
                    p.perimeter = Some(PerimeterInfo {
                        closed: *closed,
                        vertex_count: points.len(),
                        has_arcs: bulges.iter().any(|b| *b != 0.0),
                        length_mm: scale.map(|s| polyline_len(points, *closed) * s),
                    });
                }
                (
                    Some(LayerClass::Internal),
                    NeutralEntity::Polyline { .. } | NeutralEntity::Line { .. },
                ) => p.counts.internal += 1,
                (Some(LayerClass::Grain), NeutralEntity::Line { .. }) => p.counts.grain += 1,
                (Some(LayerClass::Cut), NeutralEntity::Polyline { closed: true, .. }) => {
                    p.counts.cut += 1;
                }
                (Some(LayerClass::Notch), NeutralEntity::Point { .. }) => p.counts.notch += 1,
                (Some(LayerClass::Drill), NeutralEntity::Point { .. }) => p.counts.drill += 1,
                (Some(LayerClass::Annotation), NeutralEntity::Text { text, .. }) => {
                    p.counts.text += 1;
                    match meta(text) {
                        Some((KEY_PIECE_NAME, v)) => p.name = Some(v.into()),
                        Some((KEY_PIECE_CODE, v)) => p.code = Some(v.into()),
                        Some((KEY_CUT_QUANTITY, v)) => p.cut_quantity = Some(v.into()),
                        Some((KEY_MATERIAL, v)) => p.material = Some(v.into()),
                        Some((KEY_MIRROR, v)) => p.mirror = Some(v.into()),
                        Some((KEY_PIECE_ID, v)) => p.piece_id = Some(v.into()),
                        Some((KEY_ANNOTATION, v)) => p.annotations.push(v.into()),
                        _ => p.annotations.push(text.clone()),
                    }
                }
                (Some(class), other) => {
                    *p.unclassified_layers
                        .entry(format!("{}:{}", other.layer(), other.kind()))
                        .or_insert(0) += 1;
                    amb.push(Ambiguity {
                        code: "unexpected_entity_on_layer",
                        piece: Some(b.name.clone()),
                        detail: format!("{} on {class:?} layer {}", other.kind(), other.layer()),
                        blocking: true,
                    });
                }
                (None, other) => {
                    *p.unclassified_layers
                        .entry(other.layer().to_string())
                        .or_insert(0) += 1
                }
            }
        }
        if !p.unclassified_layers.is_empty()
            && p.unclassified_layers.keys().any(|k| !k.contains(':'))
        {
            amb.push(Ambiguity {
                code: "unmapped_layers",
                piece: Some(b.name.clone()),
                detail: format!(
                    "layers not in profile {}: {}",
                    profile.reference(),
                    p.unclassified_layers
                        .keys()
                        .filter(|k| !k.contains(':'))
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                blocking: true,
            });
        }
        match perimeters {
            0 => amb.push(Ambiguity {
                code: "missing_perimeter",
                piece: Some(b.name.clone()),
                detail: "no perimeter polyline".into(),
                blocking: true,
            }),
            1 => {
                if p.perimeter.as_ref().is_some_and(|x| !x.closed) {
                    amb.push(Ambiguity {
                        code: "open_perimeter",
                        piece: Some(b.name.clone()),
                        detail: "perimeter polyline is not closed".into(),
                        blocking: true,
                    });
                }
            }
            n => amb.push(Ambiguity {
                code: "multiple_perimeters",
                piece: Some(b.name.clone()),
                detail: format!("{n} perimeter polylines"),
                blocking: true,
            }),
        }
        if p.perimeter.as_ref().is_some_and(|x| x.has_arcs) {
            amb.push(Ambiguity {
                code: "arc_segments",
                piece: Some(b.name.clone()),
                detail: "bulge (arc) segments need an approximation decision".into(),
                blocking: true,
            });
        }
        if p.name.is_none() {
            amb.push(Ambiguity {
                code: "piece_name_fallback",
                piece: Some(b.name.clone()),
                detail: format!(
                    "no {KEY_PIECE_NAME}; the block name '{}' would be used",
                    b.name
                ),
                blocking: false,
            });
        }
        if inserts > 1 {
            amb.push(Ambiguity {
                code: "repeated_insert",
                piece: Some(b.name.clone()),
                detail: format!("block inserted {inserts} times; quantity must come from {KEY_CUT_QUANTITY}, not copies"),
                blocking: true,
            });
        }
        pieces.push(p);
    }
    for (name, _) in insert_count
        .iter()
        .filter(|(n, _)| !doc.blocks.iter().any(|b| b.name == **n))
    {
        amb.push(Ambiguity {
            code: "missing_block",
            piece: Some((*name).into()),
            detail: "INSERT references an undefined block".into(),
            blocking: true,
        });
    }
    let mut names: BTreeMap<&str, usize> = BTreeMap::new();
    for p in &pieces {
        if let Some(n) = &p.name {
            *names.entry(n.as_str()).or_insert(0) += 1;
        }
    }
    for (n, c) in names.into_iter().filter(|(_, c)| *c > 1) {
        amb.push(Ambiguity {
            code: "duplicate_piece_name",
            piece: Some(n.into()),
            detail: format!("{c} pieces share this name"),
            blocking: true,
        });
    }
    if !doc.unsupported.is_empty() {
        amb.push(Ambiguity {
            code: "unsupported_entities",
            piece: None,
            detail: doc
                .unsupported
                .iter()
                .map(|(k, v)| format!("{k}×{v}"))
                .collect::<Vec<_>>()
                .join(", "),
            blocking: false,
        });
    }
    let importable = !amb.iter().any(|a| a.blocking);
    InspectionReport {
        schema_version: INSPECTION_SCHEMA,
        profile: profile.reference(),
        policy,
        units,
        pieces,
        ambiguities: amb,
        unsupported_entities: doc.unsupported.clone(),
        warnings: doc.warnings.clone(),
        importable,
    }
}
