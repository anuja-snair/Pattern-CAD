# ISSUE_PACKET — P1-029

1. **Objective** — Publish the Phase 1 synthetic mock trouser fixture set under `fixtures/mock_trouser/` and prove every asset validates (and every invalid asset fails as expected). Phase 1 / Sprint 3 / M2. Risk: Medium.
2. **Controlling requirements** — Phase 1 'Mock Trouser Block and Synthetic Fixtures' (assets list; invalid fixtures: open loop, self-intersection, checksum mismatch, forbidden plan coordinate; permanent SYNTHETIC restriction; retain forever); '.pattx v0.1 Phase 1 fixture'.
3. **Dependencies** — P1-018, P1-022, P1-024, P1-026, P1-028.
4. **Allowed paths** — `crates/generation/**` (new crate: fixture module + tests), `fixtures/mock_trouser/**`, `.gitattributes`, `Cargo.toml`, `Cargo.lock`, `tools/conformance/crate_boundaries.toml`, docs/registers.
5. **Forbidden changes** — No production values; fixture must never be edited into a production block.
6. **Contracts and schemas** — Files listed in `fixtures/mock_trouser/README.md`; block manifest binds `base_pattx_sha256` to the exact package bytes.
7. **Fixtures** — Base `.pattx` (12.8 KB), registry, profile, style + vocabulary, block manifest, recipe, POM definitions and base POM values; `invalid/` open loop, self-intersection, checksum mismatch, plan with coordinates.
8. **Implementation approach** — Fixtures are generated from code and verified byte-for-byte (UPDATE_GOLDEN to regenerate); invalid packages are derived from the valid one by targeted mutation. `.gitattributes` forces LF and binary `.pattx` so Windows checkouts cannot alter golden bytes.
9. **Tests** — 2 integration tests covering 13 published files.
10. **Commands that must pass** — `cargo test -p pattern_generation`, clippy, fmt, boundaries.
11. **Security/privacy impact** — None.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Required completion evidence** — COMPLETION_REPORT.md.
