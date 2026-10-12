//! # pattern_geometry
//!
//! Deterministic 2D geometry over CGDM v0.1 types (M1-020). This crate is the
//! only production geometry engine (FND-090): TypeScript, Python, AI providers
//! and database code must not reimplement it.
//!
//! Conventions
//! * Model space is millimetres, x to the right, y up.
//! * Every comparison takes an explicit [`ToleranceProfile`].
//! * Only IEEE-754 correctly-rounded operations (`+ - * / sqrt`) are used on
//!   paths whose results are persisted or compared, so results are
//!   bit-identical across supported platforms. No libm transcendental calls.
//! * Every public operation returns a typed [`GeometryError`] on failure.
//!
//! [`ToleranceProfile`]: pattern_domain::ToleranceProfile

pub mod curve;
pub mod error;
pub mod loops;
pub mod offset;
pub mod vec2;

pub use curve::{BoundingBox, Curve};
pub use error::GeometryError;
pub use vec2::V2;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "geometry";
