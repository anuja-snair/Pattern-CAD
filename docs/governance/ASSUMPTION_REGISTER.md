# Assumption Register

Records assumptions that underpin implementation decisions. Each assumption
must state what validates or invalidates it.

| ID | Assumption | Basis | Validates If | Invalidates If | Status |
|---|---|---|---|---|---|
| A-0001 | The LLM Handoff workspace remains available at its current path for the duration of Phase 1 | Current workspace layout | Specification provenance can be verified by checksum at any time | Workspace is moved or deleted; migration to a text-only spec repo would be required | Open |
| A-0002 | A Pattern Master will join before Phase 2 production-rule development begins | MOI §10 | Gate zero is satisfied with SME-approved trouser block, ease, POM, formulas, fit evidence, and commercial rights | Phase 1 completes but no Pattern Master is available; Phase 2 is blocked | Open |
| A-0003 | Gerber 14.2 and Optitex 2022 test systems will be available for DXF round-trip validation when required | Phase 1 pack §5, clean-room policy | DXF export is validated against actual Gerber/Optitex imports | Test systems are unavailable; DXF compatibility remains unverified | Open |
| A-0004 | The frozen toolchain baseline (Node 24.18.0, Rust 1.97.1, Python 3.13.x, PostgreSQL 18.4) is available on the target machines | Phase 1 pack §2 | P1-002 lockfiles are generated and P1-003 preflight checks pass | Toolchain versions are unavailable; ADR required to revise baseline | Confirmed for Node/Rust/Python on macOS (P1-002); PostgreSQL 18.4 not yet verified (deferred to the issue that stands up the dev DB) |
| A-0005 | P1-002 toolchain and lockfile verification performed only on a single local macOS (Apple Silicon) machine, not the "controlled Windows/macOS/Linux CI machines" the Phase 1 pack's mandatory sequence calls for | No CI system or GitHub remote exists yet (P1-001 explicitly deferred remote creation) | P1-003 (CI skeleton) adds Windows/Linux runners and re-verifies | Cross-platform lockfile/toolchain drift is discovered later, requiring lockfile regeneration | Confirmed via CI on all three OSes (A-0006) |
| A-0006 | `.github/workflows/ci.yml` (P1-003) is correctly written and will pass on Windows/Linux GitHub Actions runners the same way it passed locally on macOS | The workflow mirrors the exact commands verified locally in this session | A real GitHub Actions run on all three OSes in the matrix succeeds once a remote exists | A remote is created and the workflow fails on Windows or Linux, requiring workflow fixes | **Confirmed 2026-10-11** — GitHub Actions run 38138844436: all jobs green on ubuntu/windows/macos (after Windows fixes found by CI: journal rename, append-handle truncation, ZIP host byte, .ico resource) |
| A-0007 | Results produced in the cloud build container (rustc 1.97.0, Node 22.22.0, pnpm 10.x available) are representative of the pinned toolchain (rustc 1.97.1, Node 24.18.0, pnpm 11.21.0) | Patch-level Rust difference; no 1.97.1-only features used; static.rust-lang.org unreachable from container | Re-running make preflight on the pinned toolchain (developer Mac or CI) passes | Pinned-toolchain run fails | **Confirmed via CI 2026-10-11** (run 38138844436 uses rust-toolchain.toml 1.97.1, .nvmrc Node 24.18.0, pnpm 11.21.0, .python-version) |
| A-0008 | Schema/RLS behaviour verified on PostgreSQL 16.15 is identical on PostgreSQL 18.4 + pgvector 0.8.2 | Only PG15+ features used (UNIQUE NULLS NOT DISTINCT); no version-specific RLS semantics | CI db job on pgvector/pgvector:0.8.2-pg18 passes | CI on PG18 fails | **Confirmed 2026-10-11** — CI db job on pgvector/pgvector:0.8.2-pg18 passed (15 RLS tests, PATTERN_REQUIRE_DB=1) |
| A-0009 | A published 'shape' instruction (freehand curve through named points) can be approximated for engineering purposes by cubic Béziers through those points, with interior tangents from neighbouring points and end tangents from the adjoining construction lines | Common CAD practice; the draft names the through points and the adjoining straight lines | A Pattern SME accepts the curves against a 1:1 hand draft (SME-0009) | The SME requires other shapes — then curve rules become per-draft data (explicit controls or curve templates) | Open |

## Schema

| Column | Description |
|---|---|
| ID | Unique assumption identifier (A-NNNNN) |
| Assumption | The assumption text |
| Basis | Why the assumption is reasonable |
| Validates If | Condition that confirms the assumption is correct |
| Invalidates If | Condition that would invalidate the assumption |
| Status | Open / Confirmed / Invalidated |