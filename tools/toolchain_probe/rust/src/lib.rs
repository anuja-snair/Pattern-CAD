//! P1-002 toolchain probe.
//!
//! Exists only to give the workspace one real member so `cargo
//! generate-lockfile` produces a genuine `Cargo.lock` against the pinned
//! 1.97.1 toolchain. Contains no domain logic and must not be imported by
//! anything outside `tools/`. Delete once `crates/domain` (P1-004/005)
//! gives the workspace a real member.
