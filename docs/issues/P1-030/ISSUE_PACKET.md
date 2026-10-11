# ISSUE_PACKET — P1-030

1. **Objective** — End-to-end deterministic generation: plan validation, recipe + ordered rules compiled to kernel commands, execution with POM before/after every step, validation, generation report and a working `.pattx` revision carrying plan and report. Phase 1 / Sprint 3 / M1 (with M2). **Risk: High.**
2. **Controlling requirements** — M2-090 pipeline; M2-130 (`validate_plan`: only Module 2 decides legality of a plan); M2-100 (POM before/after); M2-150 ('invalid/uncertain input fails before geometry generation'); MOI §4.3 (plans reference IDs only); Sprint 3 gate (same inputs/versions → equivalent revision and report; synthetic restriction prevents production approval); Phase 1 fixture ('GenerationPlan/Report with review_required maximum status').
3. **Dependencies** — P1-026, P1-027, P1-029.
4. **Allowed paths** — `crates/generation/**`, `contracts/json-schema/pattern-generation-report.schema.json` (additive `restriction_labels`, ADR-0002), `fixtures/mock_trouser/generation/**`, `fixtures/contracts/pattern-generation-{plan,report}/valid/**`, docs/registers.
5. **Forbidden changes** — No approval path; no AI provider (P1-036+); no API/job wiring (P1-031+).
6. **Contracts and schemas** — `PatternGenerationPlan` / `PatternGenerationReport` mirror the Phase 0 schemas (`generation-plan/0.1`, `generation-report/0.1`); `PlanValidationReport {errors, clarifications}`; `M2.PLAN.*` rule IDs.
7. **Fixtures** — `fixture::SyntheticWorld` (all catalogues), `fixture::deterministic_plan()` (AI-disabled: provider `none`), published plan/report/output package.
8. **Implementation approach** — Validation: schema, tenant, exact body/style revisions, block in catalogue and usable, garment and fit compatibility, recipe = block recipe and authorised, body/style validators (clarifications stop generation), block ranges, rule ordering/conflicts/revisions/parameter limits. Execution on a copy of the block base with new explicit IDs and full input-revision provenance; one command per step; status `review_required` if reviewable else `working_revision_created`; never approved.
9. **Tests** — 6 integration tests.
10. **Commands that must pass** — `cargo test -p pattern_generation`, clippy, fmt, contracts, boundaries.
11. **Security/privacy impact** — Plan JSON with coordinates or formulas cannot deserialize (tested).
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Required completion evidence** — COMPLETION_REPORT.md.
