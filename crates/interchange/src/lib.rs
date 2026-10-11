//! # pattern_interchange — neutral model, DXF adapters and inspector (P1-048..P1-050)
//!
//! DXF is interchange; `.pattx`/CGDM is canonical (FND-060, M1-050).
//!
//! ```text
//! Untrusted DXF ─▶ dxf::parse (budgets, ASCII only) ─▶ NeutralDocument
//!               ─▶ inspect(policy: explicit units + grouping + profile) ─▶ InspectionReport
//!                    (ambiguities are reported, never guessed)
//! CGDM ─▶ export (profile, validated production candidate) ─▶ DXF bytes + loss report
//!       ─▶ reparse + inspect ─▶ semantic round-trip report
//! ```
//!
//! This is a clean-room implementation from the public ASCII DXF group-code
//! format. The only profile shipped is `PCAD-NEUTRAL` (our own documented
//! layer and metadata conventions). Gerber/Optitex compatibility profiles need
//! real sample exports and are not claimed (M1-051, R-0011, SME-0006).

pub mod dxf;
pub mod export;
pub mod inspect;
pub mod neutral;
pub mod profile;

pub use dxf::*;
pub use export::*;
pub use inspect::*;
pub use neutral::*;
pub use profile::*;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "interchange";
