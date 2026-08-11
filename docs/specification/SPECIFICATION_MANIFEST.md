# Specification Manifest

Portable specification provenance. Records the controlling sources for the
Pattern CAD Platform v3.0 by reference and digest — NOT by copying the binary
sources into this repository.

The controlling source files reside in the external `LLM Handoff` workspace at:

```
/Volumes/Samsung 2TB Aju/Macbook Files/Documents/Project SECom/New Projects/CAD Project/LLM Handoff/
```

## Materialised sources (SHA-256 verifiable)

| # | Name | Version | External Path | Authority | Supersedes | SHA-256 |
|---|---|---|---|---|---|---|
| 1 | Revised Master Operating Instruction | v1.0 (2026-08-09) | `LLM Handoff/MASTER_OPERATING_INSTRUCTION.md` | Controlling | — | `f63d67378aceb7a3faf5c416c5a054f5cf1c177ac4746270aac95db2ef971f91` |
| 2 | Phase 0 Revised DPR and LLM Handoff | v1.0 (2026-08-09) | `LLM Handoff/Phase 0/Pattern_CAD_v3_Revised_DPR_and_LLM_Handoff.pdf` | Controlling (highest) | — | `6a8fc60c0cdb3127c454b0d0f6c357f8b1418ae6a1a7b9da0f14ff5f4a25591f` |
| 3 | Phase 0 Complete LLM Handoff | v1.0 (2026-08-09) | `LLM Handoff/Phase 0/Pattern_CAD_v3_Complete_LLM_Handoff.md` | Controlling | — | `145cdd73651f184d1b67028824a4d0d236e3f1578601a4058c439fa7c3a78f0d` |
| 4 | Phase 1 Complete Handoff | v1.0 (2026-08-09) | `LLM Handoff/Phase 1/Pattern_CAD_Phase1_Complete_Handoff.md` | Controlling (active) | — | `dd9e7b93842445fa7c291e42ace14b7f297a60ba2d87c54d99489c490e784885` |
| 5 | Phase 1 Implementation Launch Pack | v1.0 (2026-08-09) | `LLM Handoff/Phase 1/Pattern_CAD_Phase1_Implementation_Launch_Pack.pdf` | Controlling (active) | — | `d0f690367de93d17c979a25be904caadf958af2cdb181c23edf5c3bf59e61549` |

## Non-materialised instructions

These controlling instructions exist only in conversation context and have no
materialised source file on disk. They are recorded here for provenance.
Their digest is `null` because no file exists to checksum.

| # | Title | Date | Authority | Limitation |
|---|---|---|---|---|
| NMI-001 | P1-001 Approved Issue Packet | 2026-08-11 | Controlling (P1-001) | Exists only in conversation context. Materialised as `docs/issues/P1-001/ISSUE_PACKET.md` in this repository. |
| NMI-002 | Product Owner Corrections to P1-001 Packet | 2026-08-11 | Controlling (P1-001) | Register-count correction, commit-sequence correction, CODEOWNERS decision, validation refinements. Exists only in conversation context. |

### OWNER_REQUIRED

It is recommended that non-materialised instructions be materialised as
versioned text specification files in a future text-only specification
repository to ensure cross-machine portability and auditability.

## Sources not copied

The following are explicitly NOT copied into this repository:

- PDF files (Phase 0–10 Implementation Packs, DPR)
- DOCX files (Phase 0–10 Implementation Packs)
- ZIP files (Source Pack, Implementation Pack)
- Gerber installer and manuals (clean-room quarantine)
- Generated reports and analysis documents
- Architecture PDFs and HTML
- Verification PNGs