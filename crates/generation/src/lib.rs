//! # pattern_generation — deterministic generation pipeline (P1-029, P1-030)
//!
//! ```text
//! Confirmed BodyProfile + StyleSpec
//!   -> validate applicability/completeness
//!   -> resolve BlockTemplate revision (+ supported ranges)
//!   -> resolve recipe and rule revisions
//!   -> validate PatternGenerationPlan
//!   -> compile recipe/rules to typed move_anchor commands
//!   -> deterministic kernel execution (POM before/after every step)
//!   -> validation report
//!   -> PatternGenerationReport (max status `review_required`)
//! ```

pub mod fixture;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "generation";
