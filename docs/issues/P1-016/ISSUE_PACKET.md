# ISSUE_PACKET — P1-016

1. **Objective** — `move_anchor` command (absolute or delta target, explicit control-point policy) with a documented anchor-remapping contract. Phase 1 / Sprint 2 / M1. **Risk: High** (geometry command).
2. **Controlling requirements** — Phase 1 Sprint 2 gate "Move-anchor command previews, accepts, cancels, undoes, redoes and replays"; FND-040 (commands define anchor remapping after topology change; features attach to stable anchors/curve parameters); FND-150 ("moves a semantic point"); MOI §4.2 (mm, named tolerance).
3. **Dependencies** — P1-015.
4. **Allowed paths** — `crates/commands/src/{command.rs,engine.rs}`, docs/registers.
5. **Forbidden** — Snapping/interactive tool session (P1-042/043); topology-changing commands.
6. **Contracts** — `{"type":"move_anchor","piece_id","anchor_id","target":{"mode":"absolute","position"}|{"mode":"delta","delta"},"control_policy":"keep"|"translate_adjacent"}`; `Applied.remap {invalidated_anchors, reparameterised}`; event `anchor.moved` with anchor + attached segment IDs.
7. **Fixtures** — Synthetic project.
8. **Approach** — Shared-anchor model means attached segment ends follow automatically; optional translation of adjacent cubic controls; coordinate-budget check on anchor and controls; parameter-attached features keep `t` and are reported as reparameterised; editing-level findings returned (e.g. self-intersection) without blocking.
9. **Tests** — 6 (see report).
10. **Commands** — `cargo test -p pattern_commands`, clippy, fmt.
11. **Security/privacy** — Events contain IDs only.
12. **Migration** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None. No tailoring rule decides where an anchor *should* go; the operator or an SME-approved recipe supplies targets.
15. **Evidence** — COMPLETION_REPORT.md.
