# ISSUE_PACKET — P1-017

1. **Objective** — Undo/redo over committed transactions, a durable hash-chained recovery journal, editing `Session`, and crash recovery by deterministic replay. Phase 1 / Sprint 2 / M1. **Risk: High** (commands, recovery).
2. **Controlling requirements** — FND-050 (undo/redo uses same command semantics, covers geometry and semantic metadata; commands serialisable for crash recovery and deterministic replay); M1-E3 (undo/redo, command replay, autosave journal, crash recovery); M1-110 (fixed-seed 10 000-command replay deterministic); MOI §4.4 (byte-stable where required).
3. **Dependencies** — P1-015, P1-016.
4. **Allowed paths** — `crates/commands/**`, `Cargo.toml` (sha2 pin; serde_json `float_roundtrip`), `Cargo.lock`, `tools/conformance/crate_boundaries.toml` (sha2 for commands), `.github/workflows/ci.yml` (10k replay step), docs/registers.
5. **Forbidden** — `.pattx` (P1-018), save/recovery E2E across files (P1-020).
6. **Contracts** — Journal format `pattern-cad-journal/0.1` (JSON Lines): header binds project, base revision, base-state SHA-256 and tolerance profile; records `{seq, op:{op:apply|undo|redo,…}, state_sha256, prev_sha256}`.
7. **Fixtures** — Synthetic project; fixed-seed LCG operation generator; committed cross-platform golden hash for 10 000 operations.
8. **Approach** — History stores exact before/after piece snapshots and refuses diverged projects; Session applies → journals (fsync) → records, rolling back in-memory state if journaling fails; recovery verifies header/base, chain, sequence and every post-operation state hash; torn final line ignored.
9. **Tests** — 8 integration tests (see report).
10. **Commands** — `cargo test -p pattern_commands`; `PATTERN_REPLAY_N=10000 cargo test --release -p pattern_commands --test history_journal fixed_seed`.
11. **Security/privacy** — Journal holds commands (IDs + mm deltas + names), no customer data; bounded line size; tamper-evident chain (not a signature).
12. **Migration** — New file format v0.1.
13. **Rollback** — Revert commit (serde_json feature change is backward compatible).
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
