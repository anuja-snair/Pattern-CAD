# ISSUE_PACKET — P1-060

1. **Objective** — Prepare the Pattern SME handoff: demonstration script, proven / not-proven boundary, evidence index, open human-owned items and the Phase 2 input template; request acceptance and authorisation. Phase 1 / Sprint 6 / M2. Risk: Critical (authority).
2. **Controlling requirements** — Phase 1 'Gate zero requiring the Product Owner', 'Pattern SME Input Template for Phase 2', 'Replacement process', Sprint 6 exit 'Pattern SME accepts the software demonstration and supplies/approves the separate Phase 2 real pattern-engineering pack', MOI §4.5 and §9.
3. **Dependencies** — P1-059.
4. **Allowed paths** — `docs/handoff/PHASE1_SME_HANDOFF.md`, `docs/13_PATTERN_SME_INPUT_TEMPLATE.md`, docs/registers.
5. **Forbidden changes** — No tailoring value, measurement definition, tolerance, formula, POM, DXF mapping or approval may be written by the AI; sign-off cells stay PENDING; the synthetic fixture is not edited.
6. **Contracts and schemas** — Template sections map one-to-one onto SME-0001..SME-0007, R-0004 and R-0011.
7. **Fixtures** — None.
8. **Implementation approach** — Documentation only. The template reproduces the pack's required fields as an empty form; the handoff cross-references the governance registers rather than duplicating run IDs.
9. **Tests** — Review by the Pattern SME and Product Owner.
10. **Commands that must pass** — None (documentation).
11. **Security/privacy impact** — Handoff names no customer and contains no body data; reminds that vendor samples must be lawfully obtained.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — STOP (by design): acceptance of the demonstration and authorisation of the production-rule phase require a named Pattern SME and Product Owner (R-0003, R-0004). Phase 2 must not start on AI judgement.
15. **Required completion evidence** — COMPLETION_REPORT.md; signed decisions recorded in SME_REQUIRED_REGISTER.md and RELEASE_EVIDENCE_REGISTER.md when they happen.
