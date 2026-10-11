//! Neutral interchange model: DXF content without CAD meaning attached yet.
//! Coordinates are in *drawing units* — never converted here.

use serde::Serialize;
use std::collections::BTreeMap;

pub type XY = [f64; 2];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NeutralEntity {
    Line {
        layer: String,
        start: XY,
        end: XY,
    },
    /// LWPOLYLINE or POLYLINE/VERTEX. `bulges[i]` belongs to the edge leaving vertex i.
    Polyline {
        layer: String,
        points: Vec<XY>,
        bulges: Vec<f64>,
        closed: bool,
    },
    Point {
        layer: String,
        at: XY,
    },
    Text {
        layer: String,
        at: XY,
        height: f64,
        text: String,
    },
    Insert {
        layer: String,
        block: String,
        at: XY,
        scale: XY,
        rotation_deg: f64,
    },
}

impl NeutralEntity {
    pub fn layer(&self) -> &str {
        match self {
            NeutralEntity::Line { layer, .. }
            | NeutralEntity::Polyline { layer, .. }
            | NeutralEntity::Point { layer, .. }
            | NeutralEntity::Text { layer, .. }
            | NeutralEntity::Insert { layer, .. } => layer,
        }
    }
    pub fn kind(&self) -> &'static str {
        match self {
            NeutralEntity::Line { .. } => "line",
            NeutralEntity::Polyline { .. } => "polyline",
            NeutralEntity::Point { .. } => "point",
            NeutralEntity::Text { .. } => "text",
            NeutralEntity::Insert { .. } => "insert",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NeutralBlock {
    pub name: String,
    pub base: XY,
    pub entities: Vec<NeutralEntity>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct DxfHeader {
    pub acad_version: Option<String>,
    /// Raw `$INSUNITS` value, if present. Interpreted only by explicit policy.
    pub insunits: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct NeutralDocument {
    pub header: DxfHeader,
    pub blocks: Vec<NeutralBlock>,
    pub entities: Vec<NeutralEntity>,
    /// Entity types present but not represented (counted, never dropped silently).
    pub unsupported: BTreeMap<String, usize>,
    pub warnings: Vec<String>,
}
