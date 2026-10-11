# ISSUE_PACKET — P1-011

1. **Objective** — Implement CGDM v0.1 project and garment roots in `pattern_domain`: `PatternProject`, `GarmentModel`, `MaterialDefinition`, `Provenance`, `ExtensionMap`, lifecycle status, restriction labels, and the identity part of `PatternPiece`. Phase 1 / Sprint 2 / M1. Risk: Medium.
2. **Controlling requirements** — Phase 1 "Complete CGDM v0.1" (root graph, identity and revision, synthetic restriction); FND-030; FND-040 root model; FND-060 (unknown safe extensions round-trip).
3. **Dependencies** — P1-004, P1-005.
4. **Allowed paths** — `crates/domain/src/{lib.rs,model.rs,piece.rs,test_support.rs}`, docs/registers.
5. **Forbidden** — Geometry/semantics of pieces (P1-012/013), `.pattx` (P1-018).
6. **Contracts** — Serialized root shape; `schema_version = "cgdm/0.1"`; restriction label enum (unknown labels rejected); extension keys `x-<namespace>.<name>`. JSON Schema delivered with P1-012 when the piece shape is complete.
7. **Fixtures** — Deterministic synthetic builder (`test_support.rs`).
8. **Approach** — Pieces stored once at project level, sorted by ID; models reference by ID; `check_integrity()` validates version, unique IDs, references, orphans, multi-assignment, codes, extension keys, and non-removable synthetic restriction.
9. **Tests** — 10 tests (see report).
10. **Commands** — `cargo test -p pattern_domain`, clippy, fmt, boundary check.
11. **Security/privacy** — `deny_unknown_fields` blocks smuggled fields (e.g. pixel data).
12. **Migration** — First CGDM version.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
