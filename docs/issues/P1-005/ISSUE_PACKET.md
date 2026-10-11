# ISSUE_PACKET — P1-005

1. **Objective** — Create the Rust workspace with the nine Phase 1 kernel crates and enforce their dependency boundaries automatically. Phase 1 / Sprint 1 / M1. Risk: Medium.
2. **Controlling requirements** — FND-010 monorepo shape; Phase 1 "Monorepo shape"; M1-001 forbidden items; FND-090 single Rust engine.
3. **Dependencies** — P1-002, P1-004 (complete).
4. **Allowed paths** — `Cargo.toml`, `Cargo.lock`, `crates/*/Cargo.toml`, `crates/*/src/lib.rs` (skeletons), `tools/conformance/**`, `docs/adr/**`, `docs/issues/P1-005/**`, registers; removal of `tools/toolchain_probe/rust` (superseded per D-0003).
5. **Forbidden changes** — No domain logic beyond P1-004; no geometry/command/pattx implementation (Sprint 2).
6. **Contracts** — `tools/conformance/crate_boundaries.toml` (new, ADR-0001).
7. **Fixtures** — None.
8. **Approach** — Skeleton crates with role docs; workspace lints (`unsafe_code=forbid`, `clippy::float_cmp`); Python checker over `cargo metadata`; negative unittest suite mutating the boundary config.
9. **Tests** — Committed config passes; disallowed internal edge, disallowed external crate and undeclared crate each fail.
10. **Commands** — `cargo build --workspace --locked`, `cargo clippy … -D warnings`, `cargo fmt --check`, `python3 tools/conformance/check_crate_boundaries.py`, `python3 -m unittest discover -s tools/conformance`.
11. **Security/privacy** — Forbids network/async/database crates in the kernel.
12. **Migration** — None.
13. **Rollback** — Revert commit; restore `tools/toolchain_probe/rust` member.
14. **Stop conditions** — None hit.
15. **Evidence** — COMPLETION_REPORT.md.
