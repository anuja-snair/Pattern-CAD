# ISSUE_PACKET — P1-028

1. **Objective** — Point-of-measure definitions (semantic piece/anchor paths) and a measurement service on the Rust geometry engine. Phase 1 / Sprint 3 / M2+M1. Risk: Medium.
2. **Controlling requirements** — M2-100 (POM definitions: semantic path/landmarks, method, tolerance, expected value, source; values reported before/after each major alteration phase); FND-090 (geometry only in Rust); MOI §4.5 (POM definitions and construction tolerances are SME authority).
3. **Dependencies** — P1-012, P1-014.
4. **Allowed paths** — `crates/mtm/{src/pom.rs,src/lib.rs,Cargo.toml}` (adds `pattern_geometry`), `tools/conformance/crate_boundaries.toml`, docs/registers.
5. **Forbidden changes** — No expected values or tolerances (SME-0004).
6. **Contracts and schemas** — `PomDefinition {code, label, piece_code, method, expected_mm?, tolerance_mm?, authority}`; methods `anchor_distance`, `perimeter_path`, `perimeter_length`; `PomError`.
7. **Fixtures** — 10 synthetic measure-only POMs on the mock trouser (waist width, side length, inseam length, hem width, perimeter × front/back).
8. **Implementation approach** — Resolve piece/anchors by code; distances via `Point2::distance`, paths via exact segment lengths along the sew perimeter in traversal order; any expected value or tolerance on a non-SME definition is refused.
9. **Tests** — 4 unit tests.
10. **Commands that must pass** — `cargo test -p pattern_mtm`, clippy, fmt, boundaries.
11. **Security/privacy impact** — None.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Real trouser POMs, targets and tolerances are SME_REQUIRED (SME-0004).
15. **Required completion evidence** — COMPLETION_REPORT.md.
