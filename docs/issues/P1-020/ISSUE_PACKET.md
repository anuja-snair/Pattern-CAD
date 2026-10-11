# ISSUE_PACKET — P1-020

1. **Objective** — End-to-end atomic save and crash recovery for a local project: open `.pattx`, journaled editing, save as new immutable revision, recover after crashes at every step. Phase 1 / Sprint 2 / M5. **Risk: High** (recovery, data loss).
2. **Controlling requirements** — Sprint 2 gate (".pattx writes deterministically, opens securely and recovers atomically"); FND-150 ("opens, moves a semantic point, undoes, saves atomically and reopens without drift"); FND-030 (approved bytes never modified; editing creates a new revision); M1-E3 (autosave journal, crash recovery); MOI §8 ("Never delete user work").
3. **Dependencies** — P1-017, P1-018, P1-019.
4. **Allowed paths** — `crates/workspace/**` (new crate), `crates/commands/src/{journal.rs,session.rs}` (resume APIs), `Cargo.toml`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, `docs/adr/ADR-0001…` (amendment), docs/registers.
5. **Forbidden** — SaaS sync (P1-035), offline cache (P1-053), UI wiring (P1-043).
6. **Contracts** — On-disk pair `<name>.pattx` + `<name>.pattx.journal`; stale journals archived as `.journal.<base-revision>.stale`.
7. **Fixtures** — Synthetic two-piece project in temp directories.
8. **Approach** — Save = atomic package replace (validated) then atomic journal reset; open = verify package, then replay journal if its base is the saved revision (truncating only a torn tail and continuing the hash chain, history preserved), archive it if its base is the saved revision's parent (crash between save steps), otherwise refuse as conflict without touching files.
9. **Tests** — 8 E2E tests (see report).
10. **Commands** — `cargo test -p pattern_workspace`, full workspace tests, clippy, fmt, boundaries.
11. **Security/privacy** — Files stay local; package reader budgets apply on open.
12. **Migration** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
