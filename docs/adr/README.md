# Architecture Decision Records

This directory contains Architecture Decision Records (ADRs) for the Pattern CAD
Platform v3.0.

## ADR log

| ID | Title | Status | Date |
|---|---|---|---|
| ADR-0000 | ADR process (reserved) | — | — |
| ADR-0001 | Rust kernel crate boundaries and naming | Proposed | 2026-10-11 |
| ADR-0002 | Additive fields on Phase 0 boundary schemas | Proposed | 2026-10-11 |


## Creating an ADR

1. Use the template at `docs/adr/adr-template.md`.
2. Assign the next sequential ID (ADR-0001, ADR-0002, ...).
3. Set status to `Proposed`.
4. File a PR. An ADR is accepted when the required reviewers approve it
   (per the issue packet and module ownership matrix).
5. Update this log when the ADR status changes.

## ADR statuses

- **Proposed:** Under review.
- **Accepted:** Approved and in effect.
- **Deprecated:** No longer applicable but not replaced.
- **Superseded:** Replaced by a later ADR.