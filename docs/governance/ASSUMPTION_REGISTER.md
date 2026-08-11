# Assumption Register

Records assumptions that underpin implementation decisions. Each assumption
must state what validates or invalidates it.

| ID | Assumption | Basis | Validates If | Invalidates If | Status |
|---|---|---|---|---|---|
| A-0001 | The LLM Handoff workspace remains available at its current path for the duration of Phase 1 | Current workspace layout | Specification provenance can be verified by checksum at any time | Workspace is moved or deleted; migration to a text-only spec repo would be required | Open |
| A-0002 | A Pattern Master will join before Phase 2 production-rule development begins | MOI §10 | Gate zero is satisfied with SME-approved trouser block, ease, POM, formulas, fit evidence, and commercial rights | Phase 1 completes but no Pattern Master is available; Phase 2 is blocked | Open |
| A-0003 | Gerber 14.2 and Optitex 2022 test systems will be available for DXF round-trip validation when required | Phase 1 pack §5, clean-room policy | DXF export is validated against actual Gerber/Optitex imports | Test systems are unavailable; DXF compatibility remains unverified | Open |
| A-0004 | The frozen toolchain baseline (Node 24.18.0, Rust 1.97.1, Python 3.13.x, PostgreSQL 18.4) is available on the target machines | Phase 1 pack §2 | P1-002 lockfiles are generated and P1-003 preflight checks pass | Toolchain versions are unavailable; ADR required to revise baseline | Open |

## Schema

| Column | Description |
|---|---|
| ID | Unique assumption identifier (A-NNNNN) |
| Assumption | The assumption text |
| Basis | Why the assumption is reasonable |
| Validates If | Condition that confirms the assumption is correct |
| Invalidates If | Condition that would invalidate the assumption |
| Status | Open / Confirmed / Invalidated |