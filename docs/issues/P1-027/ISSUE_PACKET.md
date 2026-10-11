# ISSUE_PACKET — P1-027

1. **Objective** — Alteration-rule manifest type, operation templates in the safe DSL, deterministic precedence/conflict validation and maximum-adjustment enforcement. Phase 1 / Sprint 3 / M2. **Risk: High.**
2. **Controlling requirements** — M2-060 (rule fields; ordered phases 1–9; 'If two rules conflict, generation fails with an explainable conflict; the engine does not choose by accident'; maximum permitted adjustment and escalation); M2-050 (typed operations only); MOI §4.5 (rule precedence is SME authority).
3. **Dependencies** — P1-025.
4. **Allowed paths** — `crates/alterations/**`, `contracts/json-schema/alteration-rule-manifest.schema.json` (additive), `fixtures/contracts/alteration-rule-manifest/**`, ADR-0002 update, docs/registers.
5. **Forbidden changes** — No real alteration rules or precedence policy.
6. **Contracts and schemas** — `AlterationRuleManifest` (`schema_version = alteration-rule/0.1`) + optional `restriction_labels` (ADR-0002); operation template = DSL recipe whose inputs are the rule parameters; typed `RuleError` variants.
7. **Fixtures** — Synthetic catalogue: centre shift (phase 3), hem shift (depends on centre shift), alternative centre shift (conflicts) — all candidate, synthetic, max 15 mm.
8. **Implementation approach** — Registration validates schema version, phase, method/input lists, max adjustment, synthetic ⇒ never approved, self-dependency, template existence, `required_inputs` = template inputs, affected pieces cover the template; immutable per revision. Ordering: usable status, method compatibility, dependency presence, conflicts (fail), sort by (phase, priority, rule_id), dependency must precede dependant (else fail). Evaluation: parameters must be exactly the declared lengths; any step above the maximum escalates.
9. **Tests** — 9 integration tests.
10. **Commands that must pass** — `cargo test -p pattern_alterations`, clippy, fmt, contracts, boundaries.
11. **Security/privacy impact** — Plan parameters cannot carry formulas or extra fields (tested).
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Real rules and precedence are SME_REQUIRED (gate zero).
15. **Required completion evidence** — COMPLETION_REPORT.md.
