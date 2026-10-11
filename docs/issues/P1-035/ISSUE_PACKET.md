# ISSUE_PACKET — P1-035

1. **Objective** — Server side of desktop sync: cursor-based state, push of immutable revisions with an expected parent, visible branches when parents diverge, and recorded (not server-performed) resolution. Phase 1 / Sprint 4 / M4. **Risk: High.**
2. **Controlling requirements** — M4-070 (steps 1–6; offline changes local until authenticated; access revocation prevents future sync), M4-060, Phase 1 Sprint 4 exit 'Immutable revision, object, approval and branch sync work across two tenants'.
3. **Dependencies** — P1-020 (local workspace), P1-033, P1-034.
4. **Allowed paths** — `services/api/src/pattern_api/{app.py,routers/sync.py,routers/artifacts.py}`, `services/api/tests/test_sync.py`, `contracts/openapi/openapi.json`, docs/registers.
5. **Forbidden changes** — No server-side merge of geometry (M4-070.6); no desktop HTTP client in kernel crates (network forbidden there; the Tauri shell client is P1-053); no schema migration.
6. **Contracts and schemas** — `GET /v1/sync/projects/{id}/state?cursor=&limit=` → `{revisions, heads, diverged, cursor, next_cursor}`; `POST /v1/sync/projects/{id}/push` (`.pattx` body, `X-Content-SHA256`, `X-Expected-Parent: <uuid>|none`, optional `X-Resolves-Heads`) → revision + `branch_point`, `heads`, `diverged`. Errors add `expected_parent_required`, `invalid_expected_parent`, `parent_mismatch`, `invalid_resolution`, `too_many_resolves`, `invalid_resolves`, `invalid_cursor`.
7. **Fixtures** — Synthetic packages from `pattern-kernel synthetic-package` with explicit parents.
8. **Implementation approach** — Push reuses the P1-034 pipeline (checksum → kernel verification → identity → parent → store → one transaction) with the extra check that the package's parent equals `X-Expected-Parent`. Heads = non-rejected/superseded revisions with no non-rejected child and not named in any revision's `summary.resolves`. A resolution is a normal child revision the desktop produced through domain commands; the server records which heads it resolves and never edits or deletes revisions. Action `sync.revisions` (pattern_maker, service_integration).
9. **Tests** — 5 DB integration tests: linear sync with cursor + offline replay; divergent branch visible then resolved (4 revisions retained); expected-parent mismatch / missing header / invalid resolution; two tenants + viewer cannot sync; rejected head drops out.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… uv run pytest services/api tests`, ruff, mypy, `validate_contracts.py`.
11. **Security/privacy impact** — Sync is authorised per request, so revoking membership stops sync immediately; local-data policy on revocation is a per-tenant decision recorded for P1-053.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Merge semantics (which edits survive) are a Pattern SME/product decision; the server only records the desktop's resolution. Cursor uses (created_at, revision_id): a transaction committing late with an earlier timestamp could be skipped by an incremental cursor — mitigated because heads are always recomputed in full; a monotonic sequence column is recommended (migration, P1-053).
15. **Required completion evidence** — COMPLETION_REPORT.md.
