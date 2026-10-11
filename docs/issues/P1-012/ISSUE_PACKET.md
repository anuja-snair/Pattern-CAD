# ISSUE_PACKET — P1-012

1. **Objective** — Implement CGDM v0.1 pattern-piece semantics: semantic anchors, tagged line/cubic segments, sew-perimeter `CurveLoop`, features (internal_line, notch, drill, dart, construction_line, point_of_measure_anchor), grain, annotations; JSON Schemas for piece and project; golden contract fixture. Phase 1 / Sprint 2 / M1. Risk: Medium–High (canonical model).
2. **Controlling requirements** — Phase 1 CGDM v0.1 "Geometry" and "Semantics"; FND-040 geometry invariants (features attach to stable anchors/curve parameters; construction distinct from sew geometry; no sampled display polylines or pixels persisted).
3. **Dependencies** — P1-011.
4. **Allowed paths** — `crates/domain/**`, `contracts/json-schema/cgdm-*.schema.json`, `fixtures/contracts/cgdm-*/**`, `tools/conformance/validate_contracts.py` (local `$ref` registry), docs/registers.
5. **Forbidden** — Geometric algorithms (P1-013/014).
6. **Contracts** — `cgdm-pattern-piece-0.1.schema.json`, `cgdm-pattern-project-0.1.schema.json` (new; ADR-free because first version). Model space: millimetres, x right, y up.
7. **Fixtures** — `synthetic` builder module (behind `test-fixtures` feature for other crates' tests); golden `synthetic_two_piece.json`; 4 invalid project fixtures; 1 valid piece fixture.
8. **Approach** — Segments reference shared anchors (exact topological connectivity); ID-keyed collections sorted for canonical bytes; integrity checks for loop connectivity/closure-by-identity, roles, references, parameters, semantic-code uniqueness, attribute finiteness.
9. **Tests** — 10 piece tests + golden test.
10. **Commands** — `cargo test -p pattern_domain`, clippy, fmt, `validate_contracts.py`.
11. **Security/privacy** — None beyond strict parsing.
12. **Migration** — None (v0.1).
13. **Rollback** — Revert commit.
14. **Stop conditions** — Semantic code vocabulary for real garments is SME territory; only synthetic codes used.
15. **Evidence** — COMPLETION_REPORT.md.
