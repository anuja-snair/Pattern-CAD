# ISSUE_PACKET — P1-033

1. **Objective** — Database-backed project API and the revision approval workflow with idempotency, optimistic concurrency, separation of duties, checksum binding, audit and outbox. Phase 1 / Sprint 4 / M4. **Risk: High.**
2. **Controlling requirements** — M4-040 (workflow; transition validates role, previous state, expected revision; append-only approvals referencing artifact checksum; production_ready needs SME); M4-050 (explicit tenant context, idempotency, pagination, optimistic concurrency, error model); M4-020 (separation of duties); FND-080; Phase 1 'API conventions'; M4-170 ('production approval cannot be forged/bypassed through API sequence').
3. **Dependencies** — P1-019, P1-032.
4. **Allowed paths** — `services/api/src/pattern_api/{db.py,db_directory.py,routers/projects.py,app.py,settings.py}`, `services/api/tests/{conftest.py,test_workflow.py}`, `services/api/pyproject.toml`, `pyproject.toml` (ruff line length 120), `uv.lock`, `contracts/openapi/openapi.json`, `.github/workflows/ci.yml` (API DB tests on PostgreSQL 18), docs/registers.
5. **Forbidden changes** — Revision creation/upload (P1-034); sync (P1-035); validation-report requirement for production release (needs server-side validation records, P1-051).
6. **Contracts and schemas** — New endpoints: `POST/GET /v1/projects`, `GET/PATCH /v1/projects/{id}` (ETag / If-Match), `GET /v1/projects/{id}/revisions`, `POST /v1/projects/{id}/revisions/{rid}/transitions` (Idempotency-Key). Errors: `forbidden_action`, `not_found`, `precondition_required`, `precondition_failed`, `invalid_cursor`, `idempotency_key_required`, `idempotency_conflict`, `checksum_mismatch`, `illegal_transition`, `separation_of_duties`, `synthetic_restricted`, `database_unavailable`.
7. **Fixtures** — Per-module migrated test database; revisions seeded directly until P1-034.
8. **Implementation approach** — `Database.tenant_tx` = one transaction with `SET LOCAL ROLE pattern_app` + `SET LOCAL app.tenant_id/actor_id` (RLS always applies); `DbDirectory` resolves OIDC principal → membership; keyset pagination with opaque cursor (≤100); absent and other-tenant resources both 404.
9. **Tests** — 7 DB integration tests.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… uv run pytest services/api tests`, ruff, mypy, contracts.
11. **Security/privacy impact** — Approval path is a security boundary (SoD, idempotency, synthetic block at API and DB).
12. **Migration impact** — None (uses migration 0001).
13. **Rollback** — Revert commit.
14. **Stop conditions** — Production release currently checks state, SoD, checksum and restrictions; requiring a server-side validation report is deferred to P1-051 (recorded).
15. **Required completion evidence** — COMPLETION_REPORT.md.
