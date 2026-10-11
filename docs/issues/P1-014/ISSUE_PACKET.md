# ISSUE_PACKET — P1-014

1. **Objective** — Curve-chain and closed-loop validation in `pattern_geometry::loops`, and the first validation report with stable rule IDs and levels in `pattern_validation`. Phase 1 / Sprint 2 / M1. **Risk: High** (geometry, validation gate).
2. **Controlling requirements** — FND-040 (production perimeter closed, ordered, non-self-intersecting); M1-040 (levels, stable rule IDs, severity, affected IDs, message, operator action; never silently repair); Phase 1 CGDM "Validation levels" (synthetic cannot enter final state); Sprint 2 gate "Open/self-intersecting … fail with typed diagnostics".
3. **Dependencies** — P1-013.
4. **Allowed paths** — `crates/geometry/src/loops.rs`, `crates/validation/**`, `crates/domain/src/lib.rs` (re-export), docs/registers.
5. **Forbidden** — Automatic repair; POM checks (P1-028/051).
6. **Contracts** — Rule IDs: `M1.LOOP.{SELF_INTERSECTION,NOT_CLOSED,ORIENTATION,ZERO_AREA}`, `M1.SEGMENT.DEGENERATE`, `M1.REF.{ANCHOR,SEGMENT}_MISSING`, `M1.COORD.BUDGET`, `M1.RESOURCE.BUDGET`, `M1.GEOM.NUMERIC`, `M1.GRAIN.{DEGENERATE,FREE_ROTATION}`, `M1.MODEL.INTEGRITY`, `M1.TOLERANCE.INVALID`, `M1.RESTRICTION.SYNTHETIC`. Rule IDs are stable once released.
7. **Fixtures** — Synthetic piece with deliberate corruptions (bow-tie, curve crossing, touching vertex, degenerate, flat, missing anchor, budget).
8. **Approach** — Collect all findings; flattened-polyline intersection with bounding-box prefilter, adjacency exclusion and tolerance-aware touching; shoelace area for orientation/zero area; 50 000-edge budget; report level = highest level with no blocking finding, capped at `production_candidate`.
9. **Tests** — 8 loop tests + 5 report tests.
10. **Commands** — `cargo test -p pattern_geometry -p pattern_validation`, clippy, fmt, boundaries.
11. **Security/privacy** — Edge budget bounds hostile input.
12. **Migration** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
