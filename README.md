# Pattern CAD Platform v3.0

**Status:** Phase 1 — Foundation bootstrap in progress.

This repository is the source code and governance home for the Pattern CAD Platform v3.0,
an independent apparel pattern CAD / made-to-measure / AI-assisted pattern engineering
platform.

## Governance

All contributors and AI models must follow the authority order documented in
[docs/governance/AUTHORITY_ORDER.md](docs/governance/AUTHORITY_ORDER.md).

The controlling specifications reside in the external `LLM Handoff` workspace.
See [docs/specification/SPECIFICATION_MANIFEST.md](docs/specification/SPECIFICATION_MANIFEST.md)
for the complete list of controlling sources and their SHA-256 digests.

## Clean-room policy

This project is developed under a clean-room policy. Gerber and Optitex are
interoperability references only. See [docs/governance/CLEAN_ROOM_POLICY.md](docs/governance/CLEAN_ROOM_POLICY.md).

## Repository structure

- `docs/governance/` — authority order, decision register, SME-required register,
  risk register, assumption register, release-evidence register, human-review-debt
  register, clean-room policy.
- `docs/adr/` — architecture decision records.
- `docs/issues/` — issue packets and completion reports.
- `docs/specification/` — portable specification provenance.
- `sme_intake/` — Pattern-Master intake forms and schemas (no production values).
- `.github/` — CODEOWNERS, PR/issue templates, branch-protection policy.

## Current phase

Phase 1 — Foundation and Synthetic Trouser Vertical Slice. See the Phase 1
Implementation Launch Pack in the `LLM Handoff` workspace for the full 60-issue
backlog and sprint gates.