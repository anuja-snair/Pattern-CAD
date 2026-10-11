# COMPLETION_REPORT — P1-007

- **Issue:** P1-007 — Create PostgreSQL 18 schema and tenant RLS baseline
- **Implementer / reviewer:** Claude (Opus 5.5) / self-review (D-0002). **High-risk → cross-model + human security review required** (HUMAN_REVIEW_DEBT).
- **Release state:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`

## Summary
`migrations/0001_foundation.sql` creates schema `pattern` with tenants, users, tenant_memberships, rights_records, artifacts, catalog_assets, projects, pattern_revisions, body_profiles, style_specs, generation_jobs, approvals, audit_events, outbox_events; role `pattern_app`; forced RLS; immutability triggers. `tools/db/migrate.py` applies files transactionally with a checksum ledger and refuses edited migrations.

## Commands executed and results
| Command | Result |
|---|---|
| `PATTERN_TEST_DATABASE_URL=… uv run pytest tests/db -q` | **Passed** — 15 passed |
| `uv run pytest -q` (all Python) with DB | **Passed** — 30 passed |
| `uv run pytest -q` without DB | 15 passed, 15 **skipped** (DB tests skip locally; CI sets `PATTERN_REQUIRE_DB=1` to fail instead) |
| `migrate.py --check` on empty DB | exit 1, `pending: 0001` (expected) |
| `migrate.py` then `--check` | `applied: 0001`, then exit 0 `pending: none` |
| `ruff check` / `ruff format --check` | **Passed** |

**Environment: blocked for target engine.** Tests ran on **PostgreSQL 16.15 + Ubuntu pgvector** (container cannot reach Docker Hub/PGDG). PostgreSQL 18.4 + pgvector 0.8.2 verification is pending CI (`ci.yml` service container added in P1-010). A-0008.

## Tests added
RLS enabled+forced on all 14 tables; app role not superuser/BYPASSRLS; no-context sees 0 rows and cannot insert; tenant isolation and ID-substitution; cross-tenant insert/update refused; cross-tenant FK reference refused; revision content immutable; revision delete refused (even owner); app role lacks DELETE; illegal status transition refused; synthetic `production_ready` refused; approvals/audit append-only; outbox publish-once; global catalogue readable but not writable; migration idempotence and tamper refusal.

## Security/privacy review
Fail-closed by construction. Open points for human review: `users` visibility via membership subquery; owner-role operations bypass RLS (by design, migrations/ops only); no retention/deletion procedure yet (M4-060, later).

## Known limitations
No down-migrations (forward-only policy; corrections are new migrations). Approval-gated `production_ready` (SME signature) is enforced later in API (P1-033); the DB only blocks synthetic revisions and illegal edges.

## Rollback
Revert commit; drop dev databases.

## Recommended next issue
P1-008 — React workspace shell and command registry.
