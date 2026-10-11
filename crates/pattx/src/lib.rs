//! # pattern_pattx
//!
//! Native .pattx v0.1 package writer/reader (FND-060). Implemented from P1-018.
//!
//! Crate-boundary rules are enforced by `tools/conformance/check_crate_boundaries.py`
//! against `tools/conformance/crate_boundaries.toml` (P1-005).

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "pattx";
