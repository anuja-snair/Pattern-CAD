//! # pattern_marker
//!
//! Marker boundary. Out of Phase 1 scope beyond crate boundary.
//!
//! Crate-boundary rules are enforced by `tools/conformance/check_crate_boundaries.py`
//! against `tools/conformance/crate_boundaries.toml` (P1-005).

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "marker";
