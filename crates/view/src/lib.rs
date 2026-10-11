//! # pattern_view — viewport camera and display projections (P1-041; M1-E1, FND-090)
//!
//! * [`Viewport`] maps model space (millimetres, y up) to screen space (CSS
//!   pixels, origin top-left, y down). It is UI state: it never touches CGDM.
//! * [`display_list`] projects a project into transient model-space polylines
//!   flattened finely enough for the current zoom. Display polylines are never
//!   persisted (Phase 1 CGDM: "sampled display polylines … are forbidden" as
//!   stored data).
//!
//! The web canvas only applies the affine matrix this crate defines. Its
//! TypeScript camera is checked against `fixtures/view/viewport_golden.json`
//! generated here, so there is one camera definition (D-0014).

pub mod camera;
pub mod display;
pub mod pick;

pub use camera::*;
pub use display::*;
pub use pick::*;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "view";
