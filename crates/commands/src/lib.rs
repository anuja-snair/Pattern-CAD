//! # pattern_commands
//!
//! Domain command contract (FND-050):
//!
//! ```text
//! user intent -> disposable preview -> DomainCommand envelope
//!   -> validate complete transaction -> atomically apply or typed failure
//!   -> DomainEvents -> render projection / autosave journal
//! ```
//!
//! * UI code never mutates CGDM; it sends commands.
//! * A transaction is applied to a copy and committed only if the whole
//!   result passes the `saveable` gate; otherwise the state is untouched.
//! * Reviewable-level problems (e.g. a self-intersection mid-edit) are allowed
//!   while editing and returned as visible findings.
//! * Commands are serialisable for crash recovery and deterministic replay; they
//!   carry every identifier they need and never generate identity themselves.

pub mod command;
pub mod engine;
pub mod event;
pub mod history;
pub mod journal;
pub mod session;

pub use command::*;
pub use engine::*;
pub use event::*;
pub use history::*;
pub use journal::*;
pub use session::*;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "commands";
