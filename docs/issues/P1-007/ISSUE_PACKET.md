# ISSUE_PACKET — P1-007

1. **Objective** — Create the Phase 1 PostgreSQL schema (14 tables) with forced row-level security, least-privilege application role, immutability guards, an immutable-migration runner and two-tenant negative tests. Phase 1 / Sprint 1 / M4. **Risk: High** (tenant isolation, migrations).
2. **Controlling requirements** — Phase 1 "Database rules" and "Phase 1 tables"; FND-030 (lifecycle states, approved bytes never modified); FND-100; M4-010/030/040; MOI §4.7; Sprint 1 gate "Two-tenant RLS negative test".
3. **Dependencies** — P1-006.
4. **Allowed paths** — `migrations/0001_foundation.sql`, `tools/db/migrate.py`, `tests/db/**`, `pyproject.toml`/`uv.lock` (psycopg dev dep, pytest config), docs/registers.
5. **Forbidden** — No API repositories/endpoints using the DB (P1-033+); no geometry columns; no production data.
6. **Contracts** — Database schema `pattern.*`; ledger `pattern_migrations.applied`; session settings `app.tenant_id`, `app.actor_id` (SET LOCAL per transaction).
7. **Fixtures** — Synthetic tenants/projects created per test run.
8. **Approach** — Composite `(tenant_id, id)` keys and FKs prevent cross-tenant references; `ENABLE`+`FORCE` RLS on all tables; `pattern.current_tenant()` returns NULL when unset (fail closed); global rows (`tenant_id IS NULL`) read-only for app role; triggers: revisions immutable except allowed status edges, synthetic → `production_ready` refused, append-only artifacts/approvals/audit, outbox publish-once; app role has no DELETE/TRUNCATE.
9. **Tests** — 15 DB tests (see report).
10. **Commands** — `uv run pytest tests/db` with `PATTERN_TEST_DATABASE_URL`; `python tools/db/migrate.py --check`.
11. **Security/privacy** — Core tenant boundary. `body_profiles.payload` is sensitive; never logged/evented (enforced in later API issues).
12. **Migration impact** — First migration. Rollback = drop database (no shared deployment exists yet).
13. **Rollback** — Revert commit.
14. **Stop conditions** — Target engine PostgreSQL 18.4 + pgvector 0.8.2 unavailable in build container → recorded EXTERNAL_ENVIRONMENT_REQUIRED (A-0008); tested on PG 16.
15. **Evidence** — COMPLETION_REPORT.md.
