//! # pattern_interchange
//!
//! Neutral interchange model and DXF adapters. DXF is interchange, never canonical. Implemented from P1-048.
//!
//! Crate-boundary rules are enforced by `tools/conformance/check_crate_boundaries.py`
//! against `tools/conformance/crate_boundaries.toml` (P1-005).

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "interchange";
