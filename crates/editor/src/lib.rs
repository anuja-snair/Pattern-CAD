//! # pattern_editor — interactive editor session (P1-042, P1-043; M1-E1, FND-050)
//!
//! [`EditorSession`] is what the desktop bridge (and later WASM) drives. It owns
//! the command [`Session`](pattern_commands::Session) and the purely
//! interactive state — selection mode, current selection and the active tool.
//! Interactive state never enters CGDM: only an accepted tool step produces a
//! [`DomainCommand`](pattern_commands::DomainCommand), executed through the
//! same engine, history and journal as every other edit.
//!
//! Move-anchor tool phases (prompt rail text comes from here):
//!
//! ```text
//! idle ──pointer on anchor──▶ picked ──pointer move / typed delta──▶ previewing
//!   ▲                           │ Esc                                  │ Enter/click: accept → command
//!   └───────────────────────────┴──────────────── Esc: cancel, nothing changed
//! ```

pub mod session;
pub mod tool;

pub use session::*;
pub use tool::*;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "editor";
