# Pattern CAD Platform v3.0

**Status:** Phase 1 — Sprints 1–3 implemented (P1-001 → P1-030), `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`. Next: Sprint 4 (P1-031).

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

## Quick start

```sh
make doctor      # check pinned toolchains (Rust 1.97.1, Node 24.18.0, pnpm 11.21.0, Python 3.13)
make bootstrap   # + install frozen project-local dependencies
make preflight   # CI-equivalent: fmt, lint, types, boundaries, contracts, tests
make db-test     # migrations + two-tenant RLS (needs PATTERN_TEST_DATABASE_URL)
make dev         # API (dev_header auth) + web shell
make desktop-dev # Tauri desktop shell
```

## Repository structure

- `crates/` — Rust kernel: `domain` (CGDM v0.1, ids, mm units, tolerance profiles),
  `geometry` (curves, loop validation), `validation` (levels, rule IDs), `commands`
  (transactions, move-anchor, undo/redo, journal), `pattx` (writer, secure reader),
  `workspace` (atomic save, crash recovery), `mtm` (measurement registry, body profile,
  style, block catalogue, POMs), `pattern_recipes` (safe recipe DSL), `alterations`
  (rule precedence), `generation` (plan validation and deterministic generation).
- `apps/web/` — React workspace shell; `apps/desktop/` — Tauri shell and native bridge.
- `packages/command_registry/` — command IDs, permissions, shortcut profiles, dispatcher.
- `services/api/` — FastAPI control plane (error contract, tenant context).
- `migrations/` — PostgreSQL schema with forced row-level security; `tests/db/` RLS tests.
- `contracts/` — JSON Schemas (Phase 0 boundary + CGDM + events), OpenAPI.
- `fixtures/contracts/` — valid/invalid contract fixtures (synthetic only).
- `fixtures/mock_trouser/` — SYNTHETIC_NOT_FOR_PRODUCTION pipeline fixture set and generated outputs.
- `tools/` — bootstrap, conformance (crate boundaries, contracts), DB migration runner.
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