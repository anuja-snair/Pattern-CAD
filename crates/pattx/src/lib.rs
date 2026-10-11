//! # pattern_pattx — native `.pattx` v0.1 package (FND-060; Phase 1 ".pattx v0.1")
//!
//! ```text
//! manifest.json                 required — format, versions, IDs, entry checksums
//! model.json                    required — project without pieces/materials/provenance
//! pieces/<piece-id>.json        one per piece
//! blocks/block-references.json  required (empty list in Phase 1 synthetic packages)
//! grades/grade-rules.json       required (empty list until grading)
//! mtm/generation-plan.json      optional
//! mtm/generation-report.json    optional
//! materials/materials.json      required
//! resources/<sha256>.<ext>      optional, content-addressed
//! audit/provenance.json         required
//! signatures/approval.json      optional until approval
//! previews/*                    optional, disposable, non-authoritative
//! ```
//!
//! *Canonical JSON* here means: UTF-8, serde field-declaration key order
//! (maps are `BTreeMap`, so sorted), no insignificant whitespace, one trailing
//! LF. Floats use shortest round-trip text and are parsed with
//! `float_roundtrip`, so reopen is bit-exact.

pub mod manifest;
pub mod reader;
pub mod writer;

pub use manifest::*;
pub use reader::*;
pub use writer::*;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "pattx";

#[derive(Debug, thiserror::Error)]
pub enum PattxError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("zip container error: {0}")]
    Zip(String),
    #[error("project is not saveable: {0}")]
    NotSaveable(String),
    #[error("invalid write option: {0}")]
    InvalidOption(String),
    #[error("package failed post-write verification: {0}")]
    Verification(String),
}

impl From<zip::result::ZipError> for PattxError {
    fn from(e: zip::result::ZipError) -> Self {
        PattxError::Zip(e.to_string())
    }
}
