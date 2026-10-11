//! # pattern_alterations
//!
//! Alteration-rule ordering and conflict detection. Rule content is SME authority. Implemented from P1-027.
//!
//! Crate-boundary rules are enforced by `tools/conformance/check_crate_boundaries.py`
//! against `tools/conformance/crate_boundaries.toml` (P1-005).

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "alterations";
