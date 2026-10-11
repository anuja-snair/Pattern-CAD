# ISSUE_PACKET — P1-013

1. **Objective** — Line and cubic Bézier primitives in `pattern_geometry`: evaluate, derivative, tangent, normal, curvature, length, arc-length parameterisation, split, bounding box, nearest projection, flattening, translation; typed failures. Phase 1 / Sprint 2 / M1. **Risk: High** (geometry).
2. **Controlling requirements** — M1-020 required primitives/operations and typed failures; FND-090 single Rust engine; MOI §4.4 cross-platform numerical equivalence.
3. **Dependencies** — P1-004, P1-012.
4. **Allowed paths** — `crates/geometry/**`, `crates/domain/src/units.rs` (hypot → sqrt), docs/registers.
5. **Forbidden** — Intersections/offsets/booleans beyond what P1-014 needs; any UI geometry.
6. **Contracts** — Rust API only (no serialized change).
7. **Fixtures** — Synthetic piece builder; deterministic LCG for property tests.
8. **Approach** — Bernstein evaluation; adaptive 5-point Gauss–Legendre length with bounded recursion; bisection arc-length inverse; de Casteljau split; derivative-root bbox; sampled + Newton projection; flatness-bounded subdivision. Only `+ − × ÷ √` on persisted/compared paths (no libm `hypot`/trig) for bit-identical cross-platform results.
9. **Tests** — 12 (see report).
10. **Commands** — `cargo test -p pattern_geometry`, clippy, fmt, boundary/epsilon check.
11. **Security/privacy** — Bounded recursion depth and iteration counts (resource budget).
12. **Migration** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
