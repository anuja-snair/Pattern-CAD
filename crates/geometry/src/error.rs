use pattern_domain::{AnchorId, SegmentId};

/// Typed geometry failures (M1-020 "Every public geometry API returns typed failures").
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum GeometryError {
    #[error("segment {0} is degenerate (shorter than the profile minimum)")]
    DegenerateCurve(SegmentId),
    #[error("curve has no defined tangent at t={0}")]
    UndefinedTangent(f64),
    #[error("parameter {0} is outside [0, 1]")]
    ParameterOutOfRange(f64),
    #[error("arc length {0} mm is outside [0, curve length]")]
    LengthOutOfRange(f64),
    #[error("anchor {0} referenced by geometry does not exist")]
    AnchorInvalidated(AnchorId),
    #[error("segment {0} referenced by geometry does not exist")]
    MissingSegment(SegmentId),
    #[error("non-finite value produced by geometry operation")]
    NonFinite,
    #[error("coordinate exceeds the tolerance profile budget")]
    CoordinateBudgetExceeded,
    #[error("loop is not closed within tolerance: gap {gap_mm} mm after segment {after}")]
    LoopNotClosed { after: SegmentId, gap_mm: f64 },
    #[error("loop self-intersects between segments {a} and {b}")]
    SelfIntersection { a: SegmentId, b: SegmentId },
    #[error("loop orientation is {found:?}, declared {declared:?}")]
    OrientationMismatch {
        declared: pattern_domain::Orientation,
        found: pattern_domain::Orientation,
    },
    #[error("loop encloses no area")]
    ZeroArea,
    #[error("operation exceeded its resource budget ({0})")]
    BudgetExceeded(&'static str),
}
