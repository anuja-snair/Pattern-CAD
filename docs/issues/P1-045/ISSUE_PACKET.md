# ISSUE_PACKET — P1-045

1. **Objective** — Style intake and confirmation for trousers with Confirmed/Inferred/Required separation; options only from the style registry. Phase 1 / Sprint 5 / M2. Risk: Medium.
2. **Controlling requirements** — M3-021 (StyleSpecDraft with confidence/evidence/questions), M3-100, P1-023 style registry (options carry no geometry).
3. **Dependencies** — P1-023, P1-037.
4. **Allowed paths** — `services/api/src/pattern_api/{routers/assistant.py,settings.py,app.py}`, `services/api/tests/test_assistant.py`, `services/api/pyproject.toml`, `uv.lock`, `services/ai-orchestrator/src/pattern_ai/py.typed`, `crates/cli/src/**` (plan check with explicit inputs), `contracts/openapi/openapi.json`, `apps/web/src/{workflow/**,pages/ProjectPage.tsx,services.ts,styles.css}`, docs/registers
5. **Forbidden changes** — No image-based style inference; no free-text options.
6. **Contracts and schemas** — `POST …/intake/style`, `POST …/style-specs`, `GET …/style-specs/latest`; errors `unknown_option`, `flag_expected`, `missing_required`, `garment_family_mismatch`.
7. **Fixtures** — Synthetic style registry.
8. **Implementation approach** — Same pattern as P1-044: draft → per-attribute accept/reject → choose remaining from registry options → server validates and stamps `confirmed`.
9. **Tests** — API: draft unconfirmed, invalid option and missing required refused, confirmation stored. Web: accept inferred, choose required, exact payload with origins.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… pytest services/api/tests` (incl. `test_assistant.py`), ruff, mypy, `validate_contracts.py`, `cargo test -p pattern_cli`, web `vitest`/`tsc`/`vite build`.
11. **Security/privacy impact** — No sensitive data beyond order notes (bounded length).
12. **Migration impact** — None.
13. **Rollback** — Revert commit (shared).
14. **Stop conditions** — Attribute set/labels are synthetic pending SME (SME-0005).
15. **Required completion evidence** — COMPLETION_REPORT.md.
