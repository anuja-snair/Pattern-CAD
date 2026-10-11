# ISSUE_PACKET — P1-004

1. **Objective** — Implement canonical typed identifiers, the millimetre unit system and the named tolerance profile in `crates/domain` (`pattern_domain`).
   Phase 1 / Sprint 1 / Module M1. Dependencies: P1-002 (complete). Risk: Medium (core value types; all geometry depends on them).
2. **Controlling requirements** — FND-030 (immutable UUID identity, names never keys); FND-040 (mm canonical, no pixels persisted, every tolerance explicit or from a named `ToleranceProfile`); MOI §4.2; Phase 1 CGDM v0.1 `Point2 {x_mm,y_mm}` finite values, "unlabelled epsilon values are forbidden".
3. **Dependencies** — P1-002 toolchain/locks.
4. **Allowed paths** — `crates/domain/**`, root `Cargo.toml` (workspace member + pinned shared deps), `Cargo.lock`, `docs/issues/P1-004/**`, governance registers.
5. **Forbidden changes** — No geometry algorithms (P1-013), no CGDM roots (P1-011), no other crates (P1-005), no garment/tailoring values.
6. **Contracts and schemas** — Serialized shapes introduced: ID = canonical lowercase hyphenated UUID string; `Point2 = {"x_mm": number, "y_mm": number}`; `ToleranceProfile` object. JSON Schemas are added with the contracts gate in P1-010.
7. **Fixtures** — None (unit tests only).
8. **Implementation approach** — Macro-generated `typed_id!` newtypes (Tenant, Actor, Project, Revision, Model, Piece, Segment, Anchor, Feature, Loop, Material, Annotation, Command); explicit `IdSource` with deterministic UUIDv5 source for replay/fixtures; `Mm` finite newtype with -0.0 normalisation; `units::boundary` the only conversion path (mm/cm/m/inch; no pixel unit exists); `ToleranceProfile` with validation, `ToleranceRegistry` immutable per `(id, version)`; built-in `SYNTHETIC_DEV` v1 numeric-robustness profile.
9. **Tests** — ID determinism, kind separation, canonical serde, nil/non-canonical rejection; non-finite rejection; JSON shape; exact boundary conversions; profile validation, registry immutability, profile-based comparisons.
10. **Commands that must pass** — `cargo build --workspace --locked`, `cargo test -p pattern_domain`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
11. **Security/privacy** — None (pure value types). Coordinate budget field prepares hostile-input bounding for `.pattx`/DXF.
12. **Migration impact** — None (first serialized types).
13. **Rollback** — Revert the commit; remove workspace member.
14. **Stop conditions** — Any need for a production construction tolerance → `SME_REQUIRED` (raised as SME-0001; not blocking because only numeric-robustness values are used).
15. **Required completion evidence** — Executed command output in COMPLETION_REPORT.md.
