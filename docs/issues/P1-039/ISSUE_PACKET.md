# ISSUE_PACKET — P1-039

1. **Objective** — Planner that turns confirmed BodyProfile + StyleSpec + rights-filtered evidence into a schema-valid PatternGenerationPlan referencing only retrieved IDs, guarded by a coordinate/formula/code firewall and domain checks, via the P1-036 gateway. Phase 1 / Sprint 4 / M3. **Risk: Critical.**
2. **Controlling requirements** — M3-023 (confirmed inputs + retrieved authorised IDs → plan; no coordinates, code, formulas or unapproved IDs), M3-070 (retrieved/user text is untrusted; reject instructions that alter policy), M3-080 (strict, bounded repair, never coerce; never production_ready), M3-130/M3-140 (100% schema-valid, 100% known IDs), MOI (AI never produces coordinates/formulas; only SME approves), Phase 1 Sprint 4 exit 'Plans contain only known IDs; coordinate/formula/prompt injection is rejected'.
3. **Dependencies** — P1-026 (plan contract), P1-036, P1-038.
4. **Allowed paths** — `services/ai-orchestrator/src/pattern_ai/{firewall.py,planner.py,mock_handlers.py}`, `services/ai-orchestrator/tests/test_planner.py`, docs/registers.
5. **Forbidden changes** — No generation execution (Module 2 revalidates and executes, P1-030); no choice of rule input *values* by the model in the mock (left for the operator/SME); no UI (P1-046).
6. **Contracts and schemas** — Output: `contracts/json-schema/pattern-generation-plan` with `status: validated`, server-set `schema_version` and `provenance` (provider, model@version, `pattern_planner@1`, timestamp). `PlanOutcome{status, plan, errors, warnings, record}`.
7. **Fixtures** — Fixture block manifest and synthetic rule manifests; confirmed synthetic body profile/style spec.
8. **Implementation approach** — Refuse without calling the model unless both inputs are confirmed and a compatible block was retrieved. Domain check (repairable): firewall scan (geometry keys, numeric tuples, formula/code patterns; UUID/timestamp/version fields exempt), tenant and input revision IDs, block ∈ bundle, recipe = block's own recipe, rules ∈ bundle, method-compatible, no duplicates or declared conflicts, parameters exactly the rule's `required_inputs`, numeric and within `maximum_adjustment_mm`, fit-case refs ∈ bundle. Notes are passed as untrusted evidence; injection phrases produce warnings, never behaviour.
9. **Tests** — 18 tests: valid plan, refusal paths, 12 parametrised adversarial outputs, geometry in open parameter maps, repair recovery, injection in notes, firewall unit.
10. **Commands that must pass** — `uv run pytest services/ai-orchestrator/tests`, ruff, mypy.
11. **Security/privacy impact** — The firewall is intentionally strict (prose like 'front/back' is treated as a formula and repaired); false positives cost a repair, false negatives would breach the MOI boundary.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Rule input values (e.g. the synthetic 'shift') need an SME-approved source (operator entry, fit case, or rule default) — not invented by the model; recorded under SME-0005/P1-046.
15. **Required completion evidence** — COMPLETION_REPORT.md.
