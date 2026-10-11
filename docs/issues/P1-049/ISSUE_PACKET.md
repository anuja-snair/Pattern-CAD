# ISSUE_PACKET — P1-049

1. **Objective** — Inspector that classifies a neutral DXF document under an explicit policy and reports every ambiguity, in the kernel, desktop bridge and web screen. Phase 1 / Sprint 5 / M1. Risk: High.
2. **Controlling requirements** — M1-052 ('never guess units or piece grouping without an explicit, visible policy'; ambiguities resolvable in a Pattern Interchange Inspector), M1-051 (named profiles), Sprint 5 exit 'DXF inspector requires explicit units/grouping and emits semantic loss report'.
3. **Dependencies** — P1-048.
4. **Allowed paths** — `crates/interchange/**`, `crates/cli/**`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, ADR-0001 (amendment), `fixtures/interchange/**`, `docs/interchange/PCAD-NEUTRAL.md`, `apps/desktop/src-tauri/**`, `apps/web/src/{interchange/**,cad/kernel.ts,pages/ProjectPage.tsx,styles.css}`, docs/registers
5. **Forbidden changes** — No ambiguity resolution editing or import commit yet; grouping only by block.
6. **Contracts and schemas** — `InspectionReport` (interchange-inspection/0.1): units resolution (explicit/header/unresolved), candidate pieces with metadata, perimeter info, counts, ambiguities {code, blocking}; desktop IPC `interchange_inspect(text, units)`; CLI `pattern-kernel dxf-inspect`.
7. **Fixtures** — Hand-built DXF samples; the exported mock trouser DXF.
8. **Implementation approach** — Units resolve only from the operator's choice or explicit acceptance of a recognised `$INSUNITS`; a conflicting header is reported; blocking ambiguities: units unresolved, loose entities, unmapped layers, wrong entity on a mapped layer, missing/open/multiple perimeters, arcs, transformed/repeated inserts, missing blocks, duplicate names. Web screen requires a units choice before inspecting.
9. **Tests** — Units never guessed (none, unknown code, explicit, conflict); grouping/layer/insert/perimeter/name ambiguities; web: explicit-units gate, header option, ambiguity display, disabled without kernel.
10. **Commands that must pass** — `cargo test -p pattern_interchange -p pattern_cli -p pattern-cad-desktop`, clippy `-D warnings`, fmt, boundary check, web vitest/tsc/build.
11. **Security/privacy impact** — DXF text crosses IPC bounded to 32 MiB and is parsed only in the kernel.
12. **Migration impact** — None.
13. **Rollback** — Revert commit (shared).
14. **Stop conditions** — Ambiguity policy needs Pattern SME/M5 confirmation (SME-0006).
15. **Required completion evidence** — COMPLETION_REPORT.md.
