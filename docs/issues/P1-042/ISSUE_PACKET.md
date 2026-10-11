# ISSUE_PACKET — P1-042

1. **Objective** — Piece/segment/anchor selection, snapping and a read-only numeric/semantic inspector, all computed by the Rust kernel. Phase 1 / Sprint 5 / M1. Risk: Medium.
2. **Controlling requirements** — M1-E1 (piece/segment/point selection modes; snap to endpoint, midpoint, construction/semantic anchor, grid; inspector exposing numeric values and validation warnings; viewport never changes geometry), FND-090 (no TypeScript geometry), FND-050 (selection commands through the registry).
3. **Dependencies** — P1-016 (anchors/commands), P1-041 (viewport).
4. **Allowed paths** — `crates/view/src/{pick.rs,display.rs,lib.rs}`, `crates/view/tests/pick.rs`, `crates/editor/**` (new; shared with P1-043), `Cargo.toml`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, ADR-0001 (amendment), `apps/desktop/src-tauri/**`, `apps/web/src/{cad/**,App.tsx,pages/ProjectPage.tsx,nativeBridge.ts,styles.css}`, docs/registers.
5. **Forbidden changes** — No crossing/window selection, multi-selection, intersection/tangent/perpendicular snaps or editable inspector fields (later issues); no grid display policy.
6. **Contracts and schemas** — `pattern_view::{pick, snap, inspect}`; `Target` (IDs only), `SnapKind`, `Inspector` (tagged piece/segment/anchor) serde contracts; desktop IPC `editor_pointer {phase: select}`, `editor_inspector`; registry commands `selection.piece|segment|anchor` now executed by the kernel.
7. **Fixtures** — Synthetic mock trouser (pattern_mtm).
8. **Implementation approach** — Apertures are given in mm (UI converts a 6 CSS px aperture through the camera) so hits are zoom-independent; deterministic tie-breaks (kind priority, distance, stable ID); piece pick = inside flattened perimeter (smaller area wins) or nearest edge; midpoint at half arc length; snaps exclude the dragged anchor and its own segments; inspector reports perimeter length, area, segment length/endpoints, anchor position and validation findings that reference the object.
9. **Tests** — Rust: anchor/segment/piece pick, outside-aperture and hostile input, snap priority/exclusion/grid, midpoint by arc length, inspector numbers/IDs. Desktop: selection mode + pick + inspector, NaN rejected. Web: view-only without kernel, 6 px aperture → mm via camera, inspector rendering.
10. **Commands that must pass** — `cargo test -p pattern_view -p pattern_editor -p pattern-cad-desktop`, clippy, boundary check, web typecheck/test/build.
11. **Security/privacy impact** — Pointer inputs are finite-checked and aperture-bounded (`MAX_APERTURE_MM`) before any search.
12. **Migration impact** — None.
13. **Rollback** — Revert commit (shared with P1-043).
14. **Stop conditions** — None.
15. **Required completion evidence** — COMPLETION_REPORT.md.
