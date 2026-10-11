# ISSUE_PACKET — P1-052

1. **Objective** — Complete the append-only audit trail: result, reason and policy version on every event; refusals, sensitive-data views, downloads, AI provider calls and plan proposals recorded; summaries restricted to identifiers, counts and codes; tenant-scoped read API. Phase 1 / Sprint 6 / M4. Risk: High.
2. **Controlling requirements** — M4-120 (coverage: security events, sensitive-data views, uploads/downloads, transitions, generation, AI provider calls, approvals; fields: actor, tenant, action, resource, result, reason, timestamp, trace ID, policy version; never raw measurements, prompts, image bytes or geometry), M4-090 (record which provider received which data classes without duplicating sensitive content), P-006 provenance.
3. **Dependencies** — P1-033, P1-036, P1-051.
4. **Allowed paths** — `migrations/0002_audit_result_policy.sql`, `services/api/src/pattern_api/{audit.py,authz.py,app.py,routers/{projects.py,artifacts.py,assistant.py,audit_log.py}}`, `services/api/tests/{test_audit.py,test_workflow.py}`, `contracts/openapi/openapi.json`, docs/registers.
5. **Forbidden changes** — No login/session events (identity provider not chosen, R-0009); no retention/legal-hold workflow; no SIEM export.
6. **Contracts and schemas** — Columns `result` (success/denied/failed), `reason` (≤500), `policy_version`; summary size ≤4 KiB; `GET /v1/audit?aggregate_id&limit&cursor` (`audit.view`). Actions added: `authz.<action>` (denied), `revision.<to>` (denied with reason), `body_profile.viewed`, `revision.downloaded`, `ai.measurement_intake`, `ai.style_intake`, `ai.plan_proposal`, `plan.proposed`.
7. **Fixtures** — Per-module migrated database; synthetic project and intake text containing a phone number.
8. **Implementation approach** — `audit.record` validates summaries against an allowlist (keys and value kinds; strings must be identifier-like; floats refused) and is the only writer; refusals are written in their own transaction so the request rollback cannot erase them; AI events record provider/model/template/call ID/input hash/data classes/redaction counts only.
9. **Tests** — Allowlist rejects values, free text, floats and unsafe keys; an end-to-end flow (intake with phone number, confirmation, sensitive view, denied view) leaves events with the right results and none of the measurement values, words or phone digits; SoD and role refusals recorded with reasons; audit API needs the role, paginates completely and is tenant-isolated; DB rejects unknown results.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… pytest services/api/tests tests/db`, ruff, mypy, `validate_contracts.py`.
11. **Security/privacy impact** — Audit never stores sensitive content by construction (allowlist), and refusals cannot be rolled back away.
12. **Migration impact** — Migration 0002: additive columns with defaults, a size constraint and two indexes; existing rows remain valid.
13. **Rollback** — New migration reverting columns would be required after deployment (migrations are immutable); before deployment, revert the commit.
14. **Stop conditions** — Login/session auditing waits for the identity provider decision (R-0009).
15. **Required completion evidence** — COMPLETION_REPORT.md.
