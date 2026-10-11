# ISSUE_PACKET — P1-015

1. **Objective** — Domain command envelope, typed operation allowlist, atomic (multi-piece) transaction engine with disposable preview, saveable gate and privacy-safe domain events. Phase 1 / Sprint 2 / M1. **Risk: High** (command transactions).
2. **Controlling requirements** — FND-050 command contract (preview → envelope → validate whole transaction → apply atomically or typed failure → events; serialisable for replay; events without sensitive payloads); M1-E3 (atomic multi-piece transactions; invalid intermediate edits previewable but never approved); M1-080 (`apply(state, command, tol) -> Result`; reject unknown operation types).
3. **Dependencies** — P1-011, P1-014.
4. **Allowed paths** — `crates/commands/**`, docs/registers.
5. **Forbidden** — Move-anchor (P1-016), history/journal (P1-017).
6. **Contracts** — `DomainCommand {command_id, schema_version="command/0.1", issued_by, kind}`; `CommandKind` tagged by `type` (`rename_piece`, `batch`); `DomainEvent {event_type, command_id, piece_id, affected_ids}`.
7. **Fixtures** — Synthetic project builder.
8. **Approach** — Apply to a clone; record per-piece before-snapshots on first touch; validate the complete result with `pattern_validation`; reject with findings if anything blocks `saveable`, else swap in and return events, editing-level findings for touched pieces, and before/after piece deltas (used by undo in P1-017). Batches cannot nest; ≤1000 commands.
9. **Tests** — 7 (see report).
10. **Commands** — `cargo test -p pattern_commands`, clippy, fmt, boundaries.
11. **Security/privacy** — Events carry IDs only (asserted). Unknown operation types fail at parse.
12. **Migration** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
