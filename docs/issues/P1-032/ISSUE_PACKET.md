# ISSUE_PACKET — P1-032

1. **Objective** — Data-driven role × action authorization matrix with a FastAPI `require(action)` dependency and an exported contract. Phase 1 / Sprint 4 / M4. **Risk: High.**
2. **Controlling requirements** — M4-020 (roles; action/resource-scoped permissions incl. view sensitive measurements, create body profile, edit pattern, submit, approve, production-release, export DXF, manage rules/blocks, publish knowledge, promote fit cases); MOI §4.5 (only Pattern SME approves); M4-160 (positive and negative authorization tests for every endpoint).
3. **Dependencies** — P1-031.
4. **Allowed paths** — `services/api/src/pattern_api/authz.py`, `services/api/tests/test_authz.py`, `contracts/authz/role-action-matrix.json`, docs/registers.
5. **Forbidden changes** — No per-resource ACLs beyond tenant scope; separation of duties is enforced by the approval workflow (P1-033).
6. **Contracts and schemas** — `contracts/authz/role-action-matrix.json` (`role-action-matrix/0.1`, status candidate); error `403 forbidden_action`. Dev-header mode reads roles from `X-Roles`.
7. **Fixtures** — None.
8. **Implementation approach** — 7 roles, 19 actions; hard invariants checked at import: SME-only actions (approve, production release, fit-case promotion) held only by `pattern_sme`; service integrations and viewers can never be granted dangerous actions; unknown roles grant nothing.
9. **Tests** — 138 parametrised role×action tests + 5 behavioural tests.
10. **Commands that must pass** — `uv run pytest services/api`, ruff, mypy strict.
11. **Security/privacy impact** — Authorization boundary; recorded as human-review debt.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — The concrete grants are a candidate policy (D-0013): Product Owner and security reviewer must confirm.
15. **Required completion evidence** — COMPLETION_REPORT.md.
