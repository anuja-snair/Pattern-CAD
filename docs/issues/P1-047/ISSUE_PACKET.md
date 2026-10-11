# ISSUE_PACKET — P1-047

1. **Objective** — Revision list and checksum-bound SME decisions (submit, approve, reject, release) with explicit synthetic restriction and server refusals shown. Phase 1 / Sprint 5 / M4. Risk: Critical.
2. **Controlling requirements** — M4-040 (checksum-bound approvals; production_ready needs SME), MOI §4.5 (only a Pattern SME approves; synthetic never production), M4-050 (idempotency), Phase 1 state rules (buttons show disabled reasons; synthetic shows persistent warning and no production-release action).
3. **Dependencies** — P1-030, P1-033, P1-046.
4. **Allowed paths** — `services/api/src/pattern_api/{routers/assistant.py,settings.py,app.py}`, `services/api/tests/test_assistant.py`, `services/api/pyproject.toml`, `uv.lock`, `services/ai-orchestrator/src/pattern_ai/py.typed`, `crates/cli/src/**` (plan check with explicit inputs), `contracts/openapi/openapi.json`, `apps/web/src/{workflow/**,pages/ProjectPage.tsx,services.ts,styles.css}`, docs/registers
5. **Forbidden changes** — No server-side validation report requirement (P1-051); no visual diff of revisions.
6. **Contracts and schemas** — Uses P1-033 endpoints; one `Idempotency-Key` per intended decision, reused on retry.
7. **Fixtures** — Synthetic demo revision (checksum of `mock_trouser_phase1.pattx`).
8. **Implementation approach** — The screen lists revisions, requires typing the first 8 checksum characters of the artifact under review, requires a reason to reject, never enables release for synthetic revisions, and displays server refusals (role, SoD, state, checksum, synthetic) as typed states.
9. **Tests** — Synthetic release never offered; checksum gate; reject reason; offline failure then retry reuses the key and sends the reviewed SHA-256; SoD refusal shown as forbidden.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… pytest services/api/tests` (incl. `test_assistant.py`), ruff, mypy, `validate_contracts.py`, `cargo test -p pattern_cli`, web `vitest`/`tsc`/`vite build`.
11. **Security/privacy impact** — Server remains the authority (P1-033); the UI adds friction, not permission.
12. **Migration impact** — None.
13. **Rollback** — Revert commit (shared).
14. **Stop conditions** — Requiring a stored validation report before release is P1-051.
15. **Required completion evidence** — COMPLETION_REPORT.md.
