//! Named compatibility profiles (M1-051). Each freezes units, layers,
//! metadata conventions and curve approximation. Only `PCAD-NEUTRAL` exists.

use pattern_domain::units::boundary::LengthUnit;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerClass {
    Perimeter,
    Internal,
    Grain,
    Notch,
    Drill,
    Annotation,
    /// Derived cutting line (pieces with seam allowances, ADR-0003).
    Cut,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Profile {
    pub id: &'static str,
    pub version: u32,
    /// Units written to `$INSUNITS` and used for coordinates on export.
    pub export_units: LengthUnit,
    pub layers: [(LayerClass, &'static str); 7],
    /// Metadata TEXT prefix (`KEY:value`) on the annotation layer.
    pub metadata_keys: [&'static str; 7],
    /// Curves are approximated by polylines with the *active tolerance
    /// profile's* flattening deviation — the profile invents no tolerance.
    pub curve_approximation: &'static str,
}

pub const KEY_PIECE_ID: &str = "PIECE_ID";
pub const KEY_PIECE_NAME: &str = "PIECE_NAME";
pub const KEY_PIECE_CODE: &str = "PIECE_CODE";
pub const KEY_CUT_QUANTITY: &str = "CUT_QUANTITY";
pub const KEY_MATERIAL: &str = "MATERIAL";
pub const KEY_MIRROR: &str = "MIRROR";
pub const KEY_ANNOTATION: &str = "ANNOTATION";

/// Pattern CAD's own neutral profile (documented in `docs/interchange/PCAD-NEUTRAL.md`).
pub fn pcad_neutral() -> Profile {
    Profile {
        id: "PCAD-NEUTRAL",
        version: 1,
        export_units: LengthUnit::Millimetre,
        layers: [
            (LayerClass::Perimeter, "PCAD_PERIMETER"),
            (LayerClass::Internal, "PCAD_INTERNAL"),
            (LayerClass::Grain, "PCAD_GRAIN"),
            (LayerClass::Notch, "PCAD_NOTCH"),
            (LayerClass::Drill, "PCAD_DRILL"),
            (LayerClass::Annotation, "PCAD_TEXT"),
            (LayerClass::Cut, "PCAD_CUT"),
        ],
        metadata_keys: [
            KEY_PIECE_ID,
            KEY_PIECE_NAME,
            KEY_PIECE_CODE,
            KEY_CUT_QUANTITY,
            KEY_MATERIAL,
            KEY_MIRROR,
            KEY_ANNOTATION,
        ],
        curve_approximation: "polyline within the tolerance profile flattening_deviation_mm",
    }
}

impl Profile {
    pub fn reference(&self) -> String {
        format!("{}@{}", self.id, self.version)
    }
    pub fn layer(&self, c: LayerClass) -> &'static str {
        self.layers
            .iter()
            .find(|(k, _)| *k == c)
            .map(|(_, n)| *n)
            .expect("all classes mapped")
    }
    pub fn classify(&self, layer: &str) -> Option<LayerClass> {
        self.layers
            .iter()
            .find(|(_, n)| *n == layer)
            .map(|(k, _)| *k)
    }
}

/// `$INSUNITS` code for a unit (public DXF header variable values).
pub fn insunits_code(u: LengthUnit) -> i64 {
    match u {
        LengthUnit::Inch => 1,
        LengthUnit::Millimetre => 4,
        LengthUnit::Centimetre => 5,
        LengthUnit::Metre => 6,
    }
}

pub fn unit_from_insunits(code: i64) -> Option<LengthUnit> {
    match code {
        1 => Some(LengthUnit::Inch),
        4 => Some(LengthUnit::Millimetre),
        5 => Some(LengthUnit::Centimetre),
        6 => Some(LengthUnit::Metre),
        _ => None,
    }
}
