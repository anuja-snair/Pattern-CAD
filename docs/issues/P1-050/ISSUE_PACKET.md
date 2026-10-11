# ISSUE_PACKET — P1-050

1. **Objective** — Export of a validated production candidate through PCAD-NEUTRAL v1 with a pre-export loss report, re-read verification and a semantic round-trip report. Phase 1 / Sprint 5 / M1. Risk: High.
2. **Controlling requirements** — M1-053 (validate production candidate first; loss report; record profile/version/units/tolerance/source revision; reparse and compare before declaring success), M1-054 (piece names, codes, quantities, units, notches, drills, grain, internal lines), Phase 1 'every loss classified exact/transformed/approximated/unsupported/ambiguous'.
3. **Dependencies** — P1-030, P1-048, P1-049.
4. **Allowed paths** — `crates/interchange/**`, `crates/cli/**`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, ADR-0001 (amendment), `fixtures/interchange/**`, `docs/interchange/PCAD-NEUTRAL.md`, `apps/desktop/src-tauri/**`, `apps/web/src/{interchange/**,cad/kernel.ts,pages/ProjectPage.tsx,styles.css}`, docs/registers
5. **Forbidden changes** — No vendor profiles; no marker/plot output; no seam-allowance regeneration.
6. **Contracts and schemas** — `ExportReport` (interchange-export/0.1) incl. SHA-256 of the bytes; `RoundTripReport` (interchange-round-trip/0.1) with per-piece checks; desktop IPC `interchange_export`; CLI `pattern-kernel dxf-export <pattx> --out <dxf>`.
7. **Fixtures** — `fixtures/interchange/mock_trouser_pcad_neutral.dxf` and `mock_trouser_round_trip.json` (goldens, `UPDATE_GOLDEN=1`).
8. **Implementation approach** — Refuse unless validation reaches production_candidate; write header/blocks/inserts per docs/interchange/PCAD-NEUTRAL.md; shortest round-trip number text; Béziers flattened at the tolerance profile deviation; losses for construction, anchors, attributes, extensions, unrepresented features, cleaned text; re-read with the parser, inspect, then compare names/codes/quantities/mirror/notches/drills/grain/internal lines/closed perimeter/vertex count and bit-exact perimeter points.
9. **Tests** — Mock trouser round trip passes with names preserved; deterministic bytes + goldens; production-candidate gate; control characters reported as transformed; CLI and desktop round trips; web export/losses/synthetic label and refusal states.
10. **Commands that must pass** — `cargo test -p pattern_interchange -p pattern_cli -p pattern-cad-desktop`, clippy `-D warnings`, fmt, boundary check, web vitest/tsc/build.
11. **Security/privacy impact** — Exports carry restriction labels; synthetic output is labelled not for production.
12. **Migration impact** — None.
13. **Rollback** — Revert commit (shared).
14. **Stop conditions** — Vendor profile mappings and loss sign-off are SME_REQUIRED (SME-0006); no real samples (R-0011).
15. **Required completion evidence** — COMPLETION_REPORT.md.
