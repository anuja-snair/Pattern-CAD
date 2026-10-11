//! # pattern_commands
//!
//! Domain command envelope, atomic transaction, undo/redo and recovery journal (FND-050). Implemented from P1-015.
//!
//! Crate-boundary rules are enforced by `tools/conformance/check_crate_boundaries.py`
//! against `tools/conformance/crate_boundaries.toml` (P1-005).

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "commands";
