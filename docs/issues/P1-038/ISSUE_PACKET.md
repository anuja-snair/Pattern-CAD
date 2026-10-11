# ISSUE_PACKET — P1-038

1. **Objective** — Catalogue retrieval for blocks/rules/recipes whose tenant, rights and approval filters run in SQL under RLS before any scoring, followed by structured compatibility, lexical scoring, dedup and a stable-ID evidence bundle. Phase 1 / Sprint 4 / M3. **Risk: High.**
2. **Controlling requirements** — M3-040/M3-042/M3-043 (separate logical indexes pointing to structured revisions), M3-050 (pipeline order; structured filters mandatory; score components and stable IDs), M4-100 (rights: uses, scope, effective/expiry, geography; fail closed), Phase 1 Sprint 4 exit 'Retrieval filters tenant/rights/approval before ranking', M3-140 (zero cross-tenant/unlicensed retrieval).
3. **Dependencies** — P1-007 (schema/RLS), P1-024 (block catalogue), P1-027 (rule catalogue).
4. **Allowed paths** — `services/ai-orchestrator/src/pattern_ai/{db.py,retrieval.py}`, `services/ai-orchestrator/tests/{conftest.py,test_retrieval.py}`, docs/registers.
5. **Forbidden changes** — No embeddings/pgvector index (no embedding model approved); no knowledge/fit-case/style-image indexes (P1-046 and later); no catalogue write path; no migration.
6. **Contracts and schemas** — `RetrievalQuery{kind, garment_family, text, method_id, fit_category, measurements_mm, geography, allow_synthetic, k}` → `EvidenceBundle{items[EvidenceItem{asset_id, kind, code, version, ref{id,revision_id}, tenant_scope, rights_record_id, restriction_labels, score{structured, lexical, vector=null, total}, compatibility[], manifest}], considered, incompatible}`.
7. **Fixtures** — Two tenants with own, foreign and global assets; rights expired/future/no-retrieval/geography; draft/retired; synthetic; wrong garment; versions.
8. **Implementation approach** — Runs as `pattern_app` with `app.tenant_id` (RLS: own + global rows). SQL requires lifecycle approved, rights permitting `retrieval`, in force on the query date, geography match, rights record visible to the tenant, and excludes `SYNTHETIC_NOT_FOR_PRODUCTION` unless opted in. Python then applies hard structured compatibility (garment, method, required confirmed measurements within supported ranges) and scores 0.6·structured + 0.4·lexical; dedupe by code keeping the highest version.
9. **Tests** — 6 tests (5 against PostgreSQL), including a hook asserting that ranking never sees filtered rows.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… uv run pytest services/ai-orchestrator/tests`, ruff, mypy.
11. **Security/privacy impact** — Defence in depth: RLS plus explicit tenant predicates; rights rows of other tenants are invisible so mismatches fail closed.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Rights records lack a review-status column required by M4-100 (needs a migration + rights workflow; recorded). Lexical scoring is a placeholder until an embedding model and retrieval metrics are agreed.
15. **Required completion evidence** — COMPLETION_REPORT.md.
