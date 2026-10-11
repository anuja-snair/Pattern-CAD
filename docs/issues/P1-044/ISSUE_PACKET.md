# ISSUE_PACKET — P1-044

1. **Objective** — Measurement intake from customer text with the assistant, and a confirmation screen that keeps Confirmed, Inferred and Required separate; the server stores only what a person confirmed. Phase 1 / Sprint 5 / M2. Risk: High.
2. **Controlling requirements** — M3-022 (body vs finished-garment vs ease; one question at a time), M3-100 (Confirmed/Inferred/Required; accept/edit/reject each inferred field), M4-090 (AI can be disabled; deterministic workflow remains), M2 registries (codes only from the registry; no imputation), Phase 1 screen acceptance (loading/empty/error/offline/forbidden/conflict states; no sensitive values in URLs).
3. **Dependencies** — P1-022 (registry/BodyProfile), P1-037 (text intake).
4. **Allowed paths** — `services/api/src/pattern_api/{routers/assistant.py,settings.py,app.py}`, `services/api/tests/test_assistant.py`, `services/api/pyproject.toml`, `uv.lock`, `services/ai-orchestrator/src/pattern_ai/py.typed`, `crates/cli/src/**` (plan check with explicit inputs), `contracts/openapi/openapi.json`, `apps/web/src/{workflow/**,pages/ProjectPage.tsx,services.ts,styles.css}`, docs/registers
5. **Forbidden changes** — No image/scan measurement; no defaults or imputation; no editing of a stored profile (new confirmation supersedes by recency).
6. **Contracts and schemas** — `GET /v1/projects/{id}/registries`, `POST …/intake/measurements` (unconfirmed draft, never stored), `POST …/body-profiles` (server sets `confirmed` and `confirmed_by`), `GET …/body-profiles/latest` (`body_profile.view_sensitive`). Errors `ai_disabled`, `registry_unavailable`, `confirmation_invalid` (field errors `unknown_code`, `duplicate`, `missing_required`).
7. **Fixtures** — Synthetic registries in `fixtures/mock_trouser`.
8. **Implementation approach** — API reuses `pattern_ai.extraction` in-process with the mock provider when `PATTERN_AI_MODE=mock`; confirmation is rebuilt server-side from the operator's decisions and validated against the registry and the body-profile contract; audit/outbox carry counts only. Web screen: textarea → draft; per-row accept/edit/reject; manual entry with explicit unit (exact conversion factors); confirm button disabled with a stated reason until every inferred value is decided and every required value exists.
9. **Tests** — API: intake draft unconfirmed; clarification questions; viewer forbidden; AI-disabled fallback with manual confirmation; confirmation field errors; server stamping; audit without values; sensitive read role; tenant isolation. Web: full accept/edit/manual flow and exact payload; demo/disabled notice; forbidden state.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… pytest services/api/tests` (incl. `test_assistant.py`), ruff, mypy, `validate_contracts.py`, `cargo test -p pattern_cli`, web `vitest`/`tsc`/`vite build`.
11. **Security/privacy impact** — Body values only in request bodies and the `body_profiles` table (RLS); never in URLs, logs, audit or events; viewing needs `body_profile.view_sensitive`.
12. **Migration impact** — None (uses migration 0001 tables).
13. **Rollback** — Revert commit (shared).
14. **Stop conditions** — Accuracy thresholds and wording for body/garment/ease remain SME_REQUIRED (SME-0005).
15. **Required completion evidence** — COMPLETION_REPORT.md.
