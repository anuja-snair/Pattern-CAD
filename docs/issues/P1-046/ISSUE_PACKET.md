# ISSUE_PACKET — P1-046

1. **Objective** — Plan proposal from confirmed inputs with full retrieval evidence and an independent Module 2 check, presented for review. Phase 1 / Sprint 5 / M3. Risk: High.
2. **Controlling requirements** — M3-023/M3-024 (plan from confirmed inputs and retrieved IDs; explain selection, confidence, warnings; Module 2 controlling), M3-050 (score components, stable IDs), M3-140 (Module 2 independently validates every executable plan), Sprint 5 exit 'Plan/validation/approval screens expose evidence and synthetic warning'.
3. **Dependencies** — P1-038, P1-039.
4. **Allowed paths** — `services/api/src/pattern_api/{routers/assistant.py,settings.py,app.py}`, `services/api/tests/test_assistant.py`, `services/api/pyproject.toml`, `uv.lock`, `services/ai-orchestrator/src/pattern_ai/py.typed`, `crates/cli/src/**` (plan check with explicit inputs), `contracts/openapi/openapi.json`, `apps/web/src/{workflow/**,pages/ProjectPage.tsx,services.ts,styles.css}`, docs/registers, `crates/cli/**`
5. **Forbidden changes** — No generation execution (job, P1-051); no fit-case retrieval.
6. **Contracts and schemas** — `POST …/plans` → `{status, plan, errors, warnings, evidence[], considered, incompatible, module2 {available, valid, errors, clarifications, note}, synthetic}`; `pattern-kernel validate-plan-synthetic <plan> [<body> <style>]`.
7. **Fixtures** — Synthetic block and alteration rule seeded as global, rights-backed, approved assets.
8. **Implementation approach** — Retrieval runs under the caller's tenant with rights/approval filters before ranking; the planner may use only retrieved IDs; Module 2 checks the plan against the confirmed body profile and style through the kernel CLI (synthetic catalogue only; otherwise reported as unavailable).
9. **Tests** — API: unconfirmed-inputs refusal; validated plan with exact block reference; injection warning; synthetic labels on evidence; Module 2 accepts; tenant and role refusals. Web: evidence table, warnings, synthetic banner, Module 2 valid/invalid/unavailable states, blocked state.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… pytest services/api/tests` (incl. `test_assistant.py`), ruff, mypy, `validate_contracts.py`, `cargo test -p pattern_cli`, web `vitest`/`tsc`/`vite build`.
11. **Security/privacy impact** — AI output reaches the screen only after schema/ID/firewall checks (P1-039) and is labelled advisory; Module 2 result is shown as controlling.
12. **Migration impact** — None.
13. **Rollback** — Revert commit (shared).
14. **Stop conditions** — Non-synthetic Module 2 catalogue arrives with P1-051.
15. **Required completion evidence** — COMPLETION_REPORT.md.
