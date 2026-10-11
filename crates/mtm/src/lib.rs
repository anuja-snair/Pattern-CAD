//! # pattern_mtm — Module 2 domain types (Phase 1 Sprint 3)
//!
//! Module 2 owns garment-domain *meaning*; Module 1 owns geometric execution
//! (M2-001). This crate provides the registries and validators that decide
//! whether inputs are complete, consistent and authorised. It deliberately
//! contains **no tailoring values**: every Phase 1 definition shipped here is
//! synthetic and labelled `SYNTHETIC_NOT_FOR_PRODUCTION`; real definitions
//! arrive from a Pattern SME through the same types (SME_REQUIRED_REGISTER).

pub mod authority;
pub mod block;
pub mod body;
pub mod measurement;
pub mod pom;
pub mod seam;
pub mod style;
pub mod synthetic;

pub use authority::*;
pub use block::*;
pub use body::*;
pub use measurement::*;
pub use pom::*;
pub use style::*;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "mtm";
