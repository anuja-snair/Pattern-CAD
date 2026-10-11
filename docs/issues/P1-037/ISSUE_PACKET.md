# ISSUE_PACKET — P1-037

1. **Objective** — Turn customer/operator text into unconfirmed BodyProfile and StyleSpec drafts with evidence, confidence, contradictions and one-at-a-time questions, via the P1-036 gateway. Phase 1 / Sprint 4 / M3. **Risk: High.**
2. **Controlling requirements** — M3-021 (StyleSpecDraft: attributes, confidence, evidence, questions), M3-022 (BodyProfileDraft: normalised values, original text/units, source/confidence, missing/contradictory; one question at a time; body vs finished-garment vs ease), M3-080, M3-100 (confirmed/inferred/required separation), M3-140 (contradictions and missing values block generation), MOI (no invented values).
3. **Dependencies** — P1-022 (measurement registry), P1-023 (style registry), P1-036.
4. **Allowed paths** — `services/ai-orchestrator/src/pattern_ai/{registry.py,extraction.py,mock_handlers.py}`, `services/ai-orchestrator/tests/{conftest.py,test_extraction.py}`, docs/registers.
5. **Forbidden changes** — No defaults or imputation; no image input (M3-030; images later with consent); no API endpoints (P1-044/P1-045 screens); no changes to registries.
6. **Contracts and schemas** — Outputs validate against `contracts/json-schema/body-profile` and `style-spec` with status `needs_confirmation`, source kind `customer_text` / `text_inference`, `confirmed: false`. `IntakeOutcome{status, draft, issues[], questions[], next_question, record}`; issue codes `unknown_code` (via repair), `unsupported_evidence` (via repair), `contradiction`, `implausible_value`, `non_body_measurement`, `garment_family_mismatch`, `input_too_long`, `extraction_failed`.
7. **Fixtures** — Synthetic registries in `fixtures/mock_trouser/`; deterministic mock handlers (literal label/value reader) stand in for a model.
8. **Implementation approach** — Model proposes candidates against an allow-list; deterministic code: domain check (registry code, evidence must be a quote of the input containing the value — else repair, then reject), unit conversion with exact factors, body/non-body separation, contradiction detection (different mm values for same code/side), registry plausible-range flags, required-code questions, contract validation of the draft.
9. **Tests** — 10 unit tests.
10. **Commands that must pass** — `uv run pytest services/ai-orchestrator/tests`, ruff, mypy strict.
11. **Security/privacy impact** — Text goes through gateway redaction; records hold hashes only. Drafts never carry `confirmed_by`; confirmation is a human action in the intake screens.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Accuracy thresholds and real intake examples are SME_REQUIRED (SME-0005). The mock reader is not a quality claim.
15. **Required completion evidence** — COMPLETION_REPORT.md.
