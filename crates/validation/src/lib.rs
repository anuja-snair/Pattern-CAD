//! # pattern_validation
//!
//! Validation reports with stable rule IDs, severity, affected IDs and operator action (M1-040). Never silently repairs geometry. Implemented from P1-014.
//!
//! Crate-boundary rules are enforced by `tools/conformance/check_crate_boundaries.py`
//! against `tools/conformance/crate_boundaries.toml` (P1-005).

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "validation";
