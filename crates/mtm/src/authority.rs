//! Who authorised a Module 2 asset. Code can only ever produce `Synthetic`
//! or `Candidate`; `SmeApproved` is set from a signed Pattern SME approval
//! record (future issue) and is never inferred.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Authority {
    /// Pipeline test data; can never reach production (Phase 1 restriction).
    Synthetic,
    /// Proposed, awaiting Pattern SME review.
    Candidate,
    /// Approved by an authorised Pattern SME (MOI §4.5).
    SmeApproved,
}

impl Authority {
    pub fn is_production_usable(self) -> bool {
        self == Authority::SmeApproved
    }
}
