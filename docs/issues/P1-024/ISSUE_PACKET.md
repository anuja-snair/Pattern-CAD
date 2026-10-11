# ISSUE_PACKET — P1-024

1. **Objective** — Block-template manifest type (Phase 0 schema + ADR-0002 additive fields), an immutable block catalogue with validation and resolution, and the synthetic mock trouser base pattern. Phase 1 / Sprint 3 / M2. Risk: Medium.
2. **Controlling requirements** — M2-040 (block is a versioned domain asset; metadata; approved blocks immutable); Phase 1 'Mock Trouser Block' (front/back line-segment pieces with semantic anchor IDs; synthetic in manifest, model, block and report; cannot be approved); FND-070.
3. **Dependencies** — P1-011, P1-022.
4. **Allowed paths** — `crates/mtm/src/{block.rs,synthetic.rs,lib.rs}`, `crates/mtm/tests/**`, `contracts/json-schema/block-template-manifest.schema.json` (additive), `fixtures/contracts/block-template-manifest/**`, `docs/adr/ADR-0002…`, docs/registers.
5. **Forbidden changes** — No real block, ease or fit policy; no approval path for synthetic assets.
6. **Contracts and schemas** — `BlockTemplateManifest` (`schema_version = block-template/0.1`) incl. optional `restriction_labels`, `base_pattx_sha256` (ADR-0002); `CatalogueEntry {manifest, base}`; `M2.BLOCK.OUT_OF_RANGE`.
7. **Fixtures** — `synthetic::mock_trouser_base()` — front (9 anchors) and back (9 anchors) line-segment pieces with semantic codes (`waist_side`, `waist_centre`, `crotch_point`, `inseam_knee`, …), knee notches, grain; coordinates arbitrary. `synthetic::block_manifest()` — candidate, synthetic, recipe ref, ranges inside the synthetic registry.
8. **Implementation approach** — Validation: schema version, measurements exist and apply to the garment, ranges declared/positive/inside registry plausibility, synthetic ⇒ never approved, approved ⇒ SME registry, base integrity, restriction and garment family agree; catalogue refuses changed content for an existing revision; candidates ordered approved → candidate → ID.
9. **Tests** — 6 unit tests + golden fixture.
10. **Commands that must pass** — `cargo test -p pattern_mtm`, clippy, fmt, `validate_contracts.py`.
11. **Security/privacy impact** — Rights record ID required on every block (rights registry enforcement arrives with P1-038).
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Real trouser block, method, ease policy and supported ranges are SME_REQUIRED (existing gate-zero items, R-0004).
15. **Required completion evidence** — COMPLETION_REPORT.md.
