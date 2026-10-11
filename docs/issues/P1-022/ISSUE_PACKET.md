# ISSUE_PACKET — P1-022

1. **Objective** — BodyProfile v0.1 Rust type matching the Phase 0 `body-profile.schema.json`, and a validator returning errors, warnings and clarifications. Phase 1 / Sprint 3 / M2. Risk: Medium (sensitive data, generation gate).
2. **Controlling requirements** — M2-030 (missing required, implausible values and unit mistakes, not-measured ≠ zero, confirmation of AI/image estimates, preserve original + normalised value, never fill with averages); M2-020; MOI §4.7 (no raw body measurements in logs); FND-070 shared types.
3. **Dependencies** — P1-021.
4. **Allowed paths** — `crates/mtm/src/{body.rs,synthetic.rs,lib.rs}`, `crates/mtm/tests/**`, `crates/domain/src/ids.rs` (new typed IDs: BodyProfile, StyleSpec, Block, Recipe, Rule, RightsRecord, Plan, Report), `fixtures/contracts/body-profile/**`, docs/registers.
5. **Forbidden changes** — No defaults, no imputation, no AI extraction (P1-037).
6. **Contracts and schemas** — Rust `BodyProfile` mirrors the authoritative schema (`schema_version = body-profile/0.1`); `MeasurementValidationReport {errors, warnings, clarifications, registry_authority, ready_for_generation}`; stable `M2.BODY.*` rule IDs.
7. **Fixtures** — Canonical synthetic profile `pattern_mtm::synthetic::body_profile()`; golden contract fixture + 3 invalid fixtures.
8. **Implementation approach** — Registry-driven checks; implausible values produce a warning + a clarification (with unit-mistake hint), never a clamp; original/normalised consistency under the tolerance profile; left/right difference requires `asymmetry_present`; estimated sources require `confirmed_by`; status must be `confirmed`. Messages carry codes only, never values.
9. **Tests** — 9 validator tests + golden fixture test.
10. **Commands that must pass** — `cargo test -p pattern_mtm`, clippy, fmt, `validate_contracts.py`.
11. **Security/privacy impact** — Body values never appear in report text (tested).
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Required completion evidence** — COMPLETION_REPORT.md.
