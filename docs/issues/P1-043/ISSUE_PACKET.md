# ISSUE_PACKET — P1-043

1. **Objective** — Interactive move-anchor tool: pick, snapped live preview, exact typed delta, accept as one undoable domain command, cancel without side effects, prompt rail guidance. Phase 1 / Sprint 5 / M1. Risk: High.
2. **Controlling requirements** — FND-050 (intent → disposable preview → DomainCommand → atomic apply/typed failure → events; undo uses the same semantics), M1-E1 (prompt rail shows phase and next input), M1-E2 (move points), Sprint 5 exit 'CAD viewport and move tool work at 100%, 400% and 1600% zoom'.
3. **Dependencies** — P1-016 (MoveAnchor command), P1-042 (selection/snapping).
4. **Allowed paths** — Same as P1-042 (shared commit, D-0015).
5. **Forbidden changes** — No multi-anchor move, rotate/scale, constraint solving or seam-allowance regeneration; no save/sync wiring (P1-053); desktop opens the synthetic document until `project.open` is wired.
6. **Contracts and schemas** — `EditorState` (document_version, can_undo/redo, dirty, selection, tool {tool, phase, prompt, anchor_id, origin, preview {target, delta, snap, piece, warnings, blocked}}); desktop IPC `editor_pointer {down|move}`, `editor_type_delta`, `editor_accept`, `editor_cancel`, `editor_state`; `dispatch_command` now executes `anchor.move`, `history.undo/redo`.
7. **Fixtures** — Synthetic mock trouser.
8. **Implementation approach** — `pattern_editor::EditorSession` wraps the command `Session`; previews run `Engine::preview` on a copy and project only the edited piece; warnings are the validation findings the result would carry; a refusal (engine error or unsaveable state) is shown before accept and returned as a typed error on accept, leaving the document unchanged.
9. **Tests** — Pick → typed delta preview (document unchanged) → accept moves exactly → undo/redo; cancel twice leaves tool; refusal outside coordinate budget; degenerate edit allowed with warning; snapping excludes the moving anchor; full pick-drag-accept at 100/400/1600 % through the camera with exact 40 px → mm delta. Desktop: bridge flow + undo. Web: pick/delta/Enter/Escape/blocked-reason wiring.
10. **Commands that must pass** — As P1-042.
11. **Security/privacy impact** — No geometry is accepted from the UI: pointer positions are intents; the kernel snaps, validates and executes.
12. **Migration impact** — None.
13. **Rollback** — Revert commit (shared with P1-042).
14. **Stop conditions** — Default control-point policy (TranslateAdjacent) needs Pattern SME confirmation (D-0015).
15. **Required completion evidence** — COMPLETION_REPORT.md.
