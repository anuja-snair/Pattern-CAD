//! # pattern_domain — Common Garment Data Model (CGDM) source types
//!
//! Controlling requirements: FND-030 (identifiers), FND-040 (CGDM, millimetre
//! canonical unit, named tolerance profiles), Phase 1 pack "Complete CGDM v0.1".
//!
//! This crate is the single origin of serialized domain types. It contains no
//! geometry algorithms (those live in `pattern_geometry`), no I/O and no UI state.
//!
//! Invariants protected here:
//! * Identifiers are immutable typed UUIDs; editable names never act as keys.
//! * Millimetres are the only persisted length unit. Conversion from other
//!   units happens exclusively through [`units::boundary`].
//! * Screen pixels have no type in this crate and therefore cannot be persisted.
//! * Every geometric comparison takes an explicit [`tolerance::ToleranceProfile`].

pub mod ids;
pub mod model;
pub mod piece;
pub mod tolerance;
pub mod units;

#[cfg(any(test, feature = "test-fixtures"))]
pub mod synthetic;

pub use ids::*;
pub use model::*;
pub use piece::*;
pub use tolerance::{
    ToleranceAuthority, ToleranceError, ToleranceProfile, ToleranceProfileId, ToleranceProfileRef,
    ToleranceRegistry,
};
pub use units::{Mm, Point2, UnitError, Vector2};
