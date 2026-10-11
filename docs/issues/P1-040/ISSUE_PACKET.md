# ISSUE_PACKET — P1-040

1. **Objective** — Repeatable evaluation of text extraction, retrieval and planning with adversarial cases, enforced safety gates and an evidence report. Phase 1 / Sprint 4 / M3. **Risk: High.**
2. **Controlling requirements** — M3-090 (extraction, retrieval, planning metrics; adversarial tests), M3-130 (golden evaluation results attached to PR; tenant/rights negative tests), M3-140 (100 % schema-valid, 100 % known IDs, zero cross-tenant/unlicensed retrieval, Module 2 independently validates plans), Sprint 4 exit criteria.
3. **Dependencies** — P1-037, P1-038, P1-039 (and P1-034 `pattern_cli`).
4. **Allowed paths** — `services/ai-orchestrator/src/pattern_ai/{evaluation.py,redaction.py}`, `services/ai-orchestrator/tests/{conftest.py,test_evaluation.py,test_gateway.py}`, `fixtures/ai_eval/**`, `crates/cli/**`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, ADR-0001 (amendment), `.github/workflows/ci.yml`, docs/registers.
5. **Forbidden changes** — No accuracy thresholds invented (SME_REQUIRED, SME-0005); no real customer data; no model claims from mock results; no change to planner/extraction behaviour except the redaction defect the suite found.
6. **Contracts and schemas** — Report `ai-eval-report/0.1`; thresholds `ai-eval-thresholds/0.1`; golden `ai-eval-extraction/0.1`; kernel `pattern-kernel-plan-check/0.1` (`pattern-kernel validate-plan-synthetic`).
7. **Fixtures** — `fixtures/ai_eval/` — 11 measurement and 4 style intake cases (3 adversarial), two-tenant retrieval world with expired / display-only / draft / synthetic / foreign-rights assets, 3 benign and 12 adversarial plan cases. All `SYNTHETIC_NOT_FOR_PRODUCTION`.
8. **Implementation approach** — Pure metric functions over golden cases; the suite runs the real pipeline with the deterministic mock provider; retrieval probes run against an isolated migrated database so the allowed set is exactly known; accepted plans are independently validated by Module 2 through the kernel CLI; `gate()` fails closed on unmeasured metrics.
9. **Tests** — Extraction safety gates; baseline case pass; adversarial coverage; zero retrieval violations incl. adversarial name/SQL-text probes; planning gates + Module 2 acceptance; gate fail-closed; full report passes enforced gates; redaction regression; Rust plan-check test.
10. **Commands that must pass** — `PATTERN_TEST_DATABASE_URL=… pytest services/ai-orchestrator/tests`; `cargo test -p pattern_cli`; ruff; mypy; boundary check.
11. **Security/privacy impact** — Adversarial suite covers prompt injection in text and notes, conflicting units, over-long input, fabricated IDs, coordinates/formulas/code, cross-tenant and unlicensed retrieval. Found and fixed: a phone number at the end of a sentence was not redacted before the provider call.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Accuracy thresholds and real labelled intake data are SME_REQUIRED (SME-0005); metrics are reported, not enforced.
15. **Required completion evidence** — COMPLETION_REPORT.md and the CI artifact `ai-eval-report`.
