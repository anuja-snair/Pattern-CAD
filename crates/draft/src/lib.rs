//! # pattern_draft — garment-neutral drafting runtime (SPIKE-001)
//!
//! A draft is *data*: a short, line-oriented program that names measurement
//! inputs, explicit parameter choices, dimension-checked values and point
//! constructions (offsets, along/extend, midpoint, bisector, intersection,
//! circle–line), then joins named points into pieces with straight lines and
//! smooth curves through points. Evaluation is deterministic and produces CGDM
//! pieces through the same integrity and validation gates as every other
//! kernel output.
//!
//! The runtime knows nothing about any garment: no measurement names, no
//! constants, no ease. Tailoring knowledge lives only in draft files supplied
//! and signed off by people. Until the Phase 2 pack approval path exists, the
//! runtime accepts only `status internal_prototype` drafts, and everything it
//! produces carries a production-blocking restriction label.

pub mod build;
pub mod eval;
pub mod lang;

pub use build::{build, DraftReport, Identity, ENGINE_VERSION, PROTOTYPE_NOTICE, REPORT_SCHEMA};
pub use eval::{
    describe, evaluate, DraftDescription, DraftInputs, PointEdit, DESCRIPTION_SCHEMA,
    INPUTS_SCHEMA, MAX_POINT_EDITS,
};
pub use lang::{parse, Draft};

use pattern_domain::{PatternProject, ToleranceProfile};

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "draft";

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum DraftError {
    #[error("line {line}: {message}")]
    Syntax { line: usize, message: String },
    #[error("line {line}: {message}")]
    Reference { line: usize, message: String },
    #[error("line {line}: {message}")]
    Evaluation { line: usize, message: String },
    #[error("inputs: {0}")]
    Input(String),
    #[error("status: {0}")]
    Status(String),
    #[error("budget: {0}")]
    Budget(String),
    #[error("geometry: {0}")]
    Geometry(String),
}

/// Parse inputs JSON (bounded) — values never appear in error messages.
pub fn parse_inputs(bytes: &[u8]) -> Result<DraftInputs, DraftError> {
    if bytes.len() > 64 * 1024 {
        return Err(DraftError::Budget("inputs file too large".into()));
    }
    serde_json::from_slice(bytes).map_err(|e| {
        DraftError::Input(format!(
            "not a valid {INPUTS_SCHEMA} document ({})",
            e.classify_label()
        ))
    })
}

trait Classify {
    fn classify_label(&self) -> &'static str;
}

impl Classify for serde_json::Error {
    fn classify_label(&self) -> &'static str {
        use serde_json::error::Category;
        match self.classify() {
            Category::Io => "io error",
            Category::Syntax => "syntax error",
            Category::Data => "unexpected or missing field",
            Category::Eof => "unexpected end of file",
        }
    }
}

/// Parse, evaluate and build in one step under the given tolerance profile.
pub fn run_with(
    source: &str,
    inputs: &DraftInputs,
    identity: &Identity,
    tol: &ToleranceProfile,
) -> Result<(PatternProject, DraftReport), DraftError> {
    let d = parse(source)?;
    let ev = evaluate(&d, inputs, tol)?;
    build(&d, &ev, identity, tol)
}

/// [`run_with`] under the development tolerance profile (`SYNTHETIC_DEV`); a
/// production profile is an SME decision (SME-0001) and arrives with Phase 2.
pub fn run(
    source: &str,
    inputs: &DraftInputs,
    identity: &Identity,
) -> Result<(PatternProject, DraftReport), DraftError> {
    run_with(source, inputs, identity, &ToleranceProfile::synthetic_dev())
}
