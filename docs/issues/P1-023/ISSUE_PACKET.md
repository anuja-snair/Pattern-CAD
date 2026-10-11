# ISSUE_PACKET — P1-023

1. **Objective** — StyleSpec v0.1 type (Phase 0 `style-spec.schema.json`), a data-driven trouser style vocabulary, and validation with per-attribute Confirmed/Inferred/Required states. Phase 1 / Sprint 3 / M2. Risk: Low–Medium.
2. **Controlling requirements** — FND-070 shared StyleSpec; Phase 1 screen spec ('AI fields display Confirmed, Inferred or Required'); M2-030 (require confirmation of AI-estimated fields); MOI §4.3 (AI may extract draft style attributes, never decide).
3. **Dependencies** — P1-021.
4. **Allowed paths** — `crates/mtm/src/{style.rs,synthetic.rs,lib.rs}`, `crates/mtm/tests/contract_fixtures.rs`, `fixtures/contracts/style-spec/**`, docs/registers.
5. **Forbidden changes** — No geometric meaning attached to options; no AI inference (P1-037).
6. **Contracts and schemas** — `StyleSpec` (`schema_version = style-spec/0.1`), `StyleRegistry` (choice/flag value types), `StyleValidationReport {errors, clarifications, states, vocabulary_authority, ready_for_generation}`; `M2.STYLE.*` rule IDs.
7. **Fixtures** — Synthetic confirmed trouser style (flat front, regular, zip fly); golden + 2 invalid contract fixtures.
8. **Implementation approach** — Vocabulary is data with `Authority::Candidate`; text/image-inferred attributes need confirmation; required attributes missing become clarifications; unknown attributes and values rejected.
9. **Tests** — 4 unit tests + golden fixture.
10. **Commands that must pass** — `cargo test -p pattern_mtm`, clippy, fmt, `validate_contracts.py`.
11. **Security/privacy impact** — None.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — The trouser option vocabulary must be confirmed by the Pattern SME (SME-0003); options carry no geometry until an approved recipe/rule uses them.
15. **Required completion evidence** — COMPLETION_REPORT.md.
