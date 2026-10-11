//! # pattern_recipes — safe drafting-recipe DSL (P1-025, P1-026; M2-050)
//!
//! A deliberately tiny, reviewable language:
//!
//! ```text
//! # comment
//! recipe <name> version <int>
//! garment <family>
//! input <measurement_code>                  # declares a required length input
//! let <name> = <expr>                       # derived value (length or scalar)
//! assert <expr> (< | <= | > | >=) <expr>    # precondition, checked before execution
//! step <id>: move <piece>.<anchor> by (<expr>, <expr>) [keep | translate_adjacent]
//! ```
//!
//! Expressions: numbers with optional `mm` unit (`12.5mm`, `0.3`), names,
//! `+ - * /`, unary minus and parentheses. Units are checked statically:
//! length±length, length×scalar, length÷scalar, length÷length→scalar;
//! length×length is rejected. A name may only refer to an earlier input/let.
//!
//! There are no loops, calls, strings, I/O or escape hatches, and every input
//! is budgeted (size, tokens, nesting, counts). The only operation in Phase 1
//! is `move`, which compiles to the kernel's allowlisted `move_anchor` command.
//! Recipe *content* is Pattern SME authority; this crate only guarantees it is
//! executed exactly and safely.

pub mod ast;
pub mod compile;
pub mod eval;
pub mod lexer;
pub mod parser;

pub use ast::*;
pub use compile::*;
pub use eval::*;
pub use parser::{parse_recipe, ParseError, RecipeLimits};

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "pattern_recipes";
