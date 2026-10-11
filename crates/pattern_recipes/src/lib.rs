//! # pattern_recipes
//!
//! Safe drafting-recipe DSL. Compiles only to allowlisted typed commands; never evaluates free-form formulas. Implemented from P1-025.
//!
//! Crate-boundary rules are enforced by `tools/conformance/check_crate_boundaries.py`
//! against `tools/conformance/crate_boundaries.toml` (P1-005).

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "pattern_recipes";
