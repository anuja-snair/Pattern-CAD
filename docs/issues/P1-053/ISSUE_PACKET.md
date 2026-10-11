# ISSUE_PACKET — P1-053

1. **Objective** — Desktop-side offline cache and durable push queue for the P1-035 sync API: offline saves are queued, pushed parents-first with backoff and lease-based recovery; conflicts and rejections are kept locally; remote revisions are cached by checksum. Phase 1 / Sprint 6 / M5. Risk: High.
2. **Controlling requirements** — M4-070 (sync unit = immutable revision; upload if absent; expected parent; divergent parents create visible branches; offline changes stay local until authenticated), INT-007, FND-090 (sync transfers immutable revisions, never fine-grained geometry), Sprint 6 exit 'Offline edit, queued sync, branch conflict and recovery lose no work'.
3. **Dependencies** — P1-020 (workspace), P1-035 (sync API).
4. **Allowed paths** — `crates/sync/**` (new), `crates/cli/**` (`pattern-kernel sync …`), `Cargo.toml`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, ADR-0001 (amendment), `services/api/tests/test_offline_sync.py`, docs/registers.
5. **Forbidden changes** — No network code in Rust kernel crates; no automatic geometry merge; no deletion of local revisions by sync.
6. **Contracts and schemas** — `desktop-sync-state/0.1` state file; `PushRequest` (expected parent, resolves), `PushOutcome` (accepted / refused {http_status, code} / transient); `SyncStatus` (queued, in flight, synced, conflicts, rejected, heads, diverged, missing remote objects, next retry); CLI `pattern-kernel sync <dir> <tenant> <project> enqueue|next|complete|remote|cache|status`.
7. **Fixtures** — Synthetic packages re-identified per revision (`synthetic-package`).
8. **Implementation approach** — Queue entries are validated with the kernel reader on enqueue and stored content-addressed; `next_push` holds children until their parents are synced and honours backoff; in-flight entries without an outcome are re-sent after a lease (the server replays idempotently); parent_mismatch/revision_conflict/unknown_parent → conflict (person merges); 401/429 → retry later; other refusals → rejected but retained; remote revisions are cached only after checksum and reader verification; state is written atomically.
9. **Tests** — Rust: parents-first ordering, backoff and crash/lease recovery, branch reported as diverged, conflict/rejection keep the object, remote cache verification, wrong-project and junk refused, tampered object detected. End to end (FastAPI + PostgreSQL + kernel CLI as host): two offline desktops, base+child pushed, second desktop pulls/caches, branches, merges with resolves → single head, all four revisions on the server, both desktops keep their work; unknown parent kept locally as a conflict.
10. **Commands that must pass** — `cargo test -p pattern_sync -p pattern_cli`, clippy, boundaries; `PATTERN_TEST_DATABASE_URL=… pytest services/api/tests`.
11. **Security/privacy impact** — Queue state is per tenant/project; packages from another project are refused; cached objects are verified on read.
12. **Migration impact** — None (local state files only).
13. **Rollback** — Revert commit.
14. **Stop conditions** — The desktop UI host loop (online detection, background pushes, status-bar indicator) is not yet wired; the kernel CLI host proves the protocol end to end.
15. **Required completion evidence** — COMPLETION_REPORT.md.
