# ISSUE_PACKET — P1-026

1. **Objective** — Compile evaluated recipe steps into allowlisted `move_anchor` kernel commands by resolving semantic references, and ship the synthetic mock trouser recipe. Phase 1 / Sprint 3 / M2+M1. **Risk: High.**
2. **Controlling requirements** — M2-050 ('Recipes are compiled/validated and executed through Module 1 commands'); M1-080 ('Recipe/alteration operations … must compile to allowlisted typed domain commands. Module 1 rejects unknown operation types and invalid anchor IDs'); Sprint 3 gate ('Mock recipe compiles only to allowlisted commands').
3. **Dependencies** — P1-015, P1-025.
4. **Allowed paths** — `crates/pattern_recipes/{src/compile.rs,src/lib.rs,Cargo.toml,tests/compile.rs}`, `fixtures/mock_trouser/mock_trouser_phase1.recipe`, docs/registers.
5. **Forbidden changes** — No new kernel operations; no real recipe content.
6. **Contracts and schemas** — `CompiledStep {step_id, piece_id, anchor_id, dx_mm, dy_mm, command}`; `CompileError` (unknown/ambiguous piece, unknown anchor, non-finite).
7. **Fixtures** — `fixtures/mock_trouser/mock_trouser_phase1.recipe` — 3 synthetic inputs, 4 lets, 2 asserts, 12 moves on front/back; header states SYNTHETIC_NOT_FOR_PRODUCTION and that no number has tailoring meaning.
8. **Implementation approach** — Piece by unique `piece_code`, anchor by `semantic_code`; one delta `move_anchor` command per step (granular POM/undo); command IDs from an explicit `IdSource`.
9. **Tests** — 6 integration tests.
10. **Commands that must pass** — `cargo test -p pattern_recipes`, clippy, fmt, boundaries.
11. **Security/privacy impact** — None.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Real recipe content is SME_REQUIRED (gate zero).
15. **Required completion evidence** — COMPLETION_REPORT.md.
