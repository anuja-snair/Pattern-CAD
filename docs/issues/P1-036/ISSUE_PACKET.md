# ISSUE_PACKET — P1-036

1. **Objective** — Provider-independent gateway with a deterministic mock provider, server-controlled prompt/policy registry, redaction, strict structured-output handling, bounded repair, fallback and a content-free call record. Phase 1 / Sprint 4 / M3. **Risk: High.**
2. **Controlling requirements** — M3-010 (gateway record fields; no provider conversation as product state), M3-070 (server-controlled policy, untrusted evidence, redaction), M3-080 (strict parse, bounded repair, fallback, never coerce; status never production_ready), M3-120 Sprint A, M4-090 (tenant disablement, provider allowlist/region/retention, image consent, data classes recorded without content).
3. **Dependencies** — P1-006, P1-022, P1-023.
4. **Allowed paths** — `services/ai-orchestrator/**` (new uv member `pattern-ai`), `pyproject.toml` (workspace member, testpaths, mypy override for untyped jsonschema), `uv.lock`, `.github/workflows/ci.yml` (mypy/pytest paths), docs/registers.
5. **Forbidden changes** — No real provider client (DeepSeek/Qwen/GLM selection is an open product decision, R-0010); no network calls; no API endpoint wiring (P1-046/P1-052).
6. **Contracts and schemas** — `ProviderInfo`, `ProviderRequest`, `Completion`, `Provider` protocol; `TenantAiPolicy`; `GatewayRecord`/`Attempt`; `Status` ∈ {validated, needs_clarification, rejected}. Model-facing draft schemas `pattern-ai/measurement-extraction/1`, `pattern-ai/style-extraction/1`; templates `measurement_intake@1`, `style_intake@1`, `pattern_planner@1`; `system-policy/0.1`.
7. **Fixtures** — Mock handlers and scripted replies in tests; no customer data.
8. **Implementation approach** — `Gateway.run`: tenant policy → eligible providers (allowlist, region, no-retention, modality) → redaction (email/url/secret-like/phone; counts only) → per provider up to 1+max_repairs attempts: strict JSON (no prose, duplicates or NaN) → JSON Schema → optional domain check (errors repair, or ask for clarification) → fallback on outage/invalid output → rejected. Cost ceiling per call. Records hold hashes, versions, latency, tokens, cost and outcomes — never content.
9. **Tests** — 8 unit tests.
10. **Commands that must pass** — `uv run pytest services/ai-orchestrator/tests`, ruff, mypy strict.
11. **Security/privacy impact** — Redaction is pattern-based and conservative about measurement lists (space-separated national phone numbers are not redacted); callers must send structured minimal fields. Retained-data providers are excluded unless the tenant allows them.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Choice of real providers, regions and retention terms requires Product Owner + privacy/legal decision (recorded as R-0010).
15. **Required completion evidence** — COMPLETION_REPORT.md.
