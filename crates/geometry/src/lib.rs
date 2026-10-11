//! # pattern_geometry
//!
//! Deterministic 2D geometry over CGDM types. Owns every production geometry computation (FND-090: no TypeScript/Python/AI reimplementation). Implemented from P1-013.
//!
//! Crate-boundary rules are enforced by `tools/conformance/check_crate_boundaries.py`
//! against `tools/conformance/crate_boundaries.toml` (P1-005).

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "geometry";
