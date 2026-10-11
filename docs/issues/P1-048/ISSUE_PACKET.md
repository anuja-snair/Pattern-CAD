# ISSUE_PACKET — P1-048

1. **Objective** — Bounded ASCII DXF reader producing a neutral interchange model (header units, blocks, entities, unsupported counts). Phase 1 / Sprint 5 / M1. Risk: High.
2. **Controlling requirements** — M1-052 (sandbox/resource checks → syntactic parse → neutral model), FND-060 (DXF is interchange), Sprint 5 exit 'DXF inspector requires explicit units/grouping'.
3. **Dependencies** — P1-004, P1-012.
4. **Allowed paths** — `crates/interchange/**`, `crates/cli/**`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, ADR-0001 (amendment), `fixtures/interchange/**`, `docs/interchange/PCAD-NEUTRAL.md`, `apps/desktop/src-tauri/**`, `apps/web/src/{interchange/**,cad/kernel.ts,pages/ProjectPage.tsx,styles.css}`, docs/registers
5. **Forbidden changes** — No DXF→CGDM conversion yet (user-confirmed import revision is later); no binary DXF; no SPLINE/ARC/CIRCLE support (counted as unsupported).
6. **Contracts and schemas** — `NeutralDocument {header {acad_version, insunits}, blocks, entities, unsupported, warnings}`, `NeutralEntity` (line, polyline with bulges, point, text, insert); `DxfError` typed failures; `DxfLimits` budgets.
7. **Fixtures** — Hand-built DXF samples in tests; mutation inputs generated deterministically.
8. **Implementation approach** — Group-code pairs with line numbers; sections HEADER/BLOCKS/ENTITIES; LWPOLYLINE and POLYLINE/VERTEX/SEQEND; budgets for bytes, pairs, entities, vertices, blocks and text; non-finite numbers rejected; non-UTF-8 decoded as Latin-1 with a warning.
9. **Tests** — Parse of blocks/inserts/header; binary refusal; truncation; bad group code; NaN; VERTEX outside POLYLINE; entity budget; size budget; unsupported counting; Latin-1 warning; 3000 mutated inputs never panic.
10. **Commands that must pass** — `cargo test -p pattern_interchange -p pattern_cli -p pattern-cad-desktop`, clippy `-D warnings`, fmt, boundary check, web vitest/tsc/build.
11. **Security/privacy impact** — Parser assumes hostile input; every structure is budgeted; errors carry line numbers, no file content.
12. **Migration impact** — None.
13. **Rollback** — Revert commit (shared).
14. **Stop conditions** — Vendor-specific entities and conventions need samples (R-0011).
15. **Required completion evidence** — COMPLETION_REPORT.md.
