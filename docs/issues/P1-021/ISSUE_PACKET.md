# ISSUE_PACKET — P1-021

1. **Objective** — Versioned, immutable measurement-definition registry in new crate `pattern_mtm`, with a synthetic Phase 1 registry. Phase 1 / Sprint 3 / M2. Risk: Medium.
2. **Controlling requirements** — M2-020 (definition fields: code, labels, procedure, type, units, applicability, range policy, required/optional/derived/not-derivable, derivation version, privacy); M2-150 (no hidden formulas); MOI §4.5/§4.8 (no invented measurement definitions).
3. **Dependencies** — P1-004, P1-011.
4. **Allowed paths** — `crates/mtm/**` (new), `Cargo.toml`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, `docs/adr/ADR-0001…` (amendment), docs/registers.
5. **Forbidden changes** — No real body landmarks, ranges or derivation formulas.
6. **Contracts and schemas** — Rust types `MeasurementDefinition`, `MeasurementRegistry`, `Authority {synthetic, candidate, sme_approved}`.
7. **Fixtures** — `synthetic_phase1` registry: `synthetic_girth_a/b`, `synthetic_length_a/b`, `synthetic_class_c` — deliberately non-anatomical names.
8. **Implementation approach** — Definitions validated on registry construction; a registry cannot contain definitions of lower authority than itself (synthetic can never be smuggled into an SME registry).
9. **Tests** — 5 unit tests.
10. **Commands that must pass** — `cargo test -p pattern_mtm`, clippy, fmt, boundaries.
11. **Security/privacy impact** — All definitions carry `privacy: sensitive_body` for downstream logging rules.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Real trouser measurement ontology is SME_REQUIRED (SME-0002) — not blocking because the slice is synthetic.
15. **Required completion evidence** — COMPLETION_REPORT.md.
