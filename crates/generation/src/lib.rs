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
//!   -> working .pattx revision carrying plan + report
//! ```
//!
//! The output is never approved here: approval is a separate, human, Pattern
//! SME workflow (P1-033/P1-047), and synthetic output can never be approved.

pub mod fixture;
pub mod pipeline;
pub mod plan;
pub mod production;

pub use pipeline::*;
pub use plan::*;
pub use production::*;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "generation";
