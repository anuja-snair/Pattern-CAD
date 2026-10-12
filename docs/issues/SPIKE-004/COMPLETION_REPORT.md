# COMPLETION_REPORT — SPIKE-004

- **Issue:** SPIKE-004 — Live evaluation install on the owner's laptop
- **Implementer / reviewer:** Claude (Opus 5.5); self-review only (D-0002). Security review outstanding (evaluation identity endpoint).
- **Release state:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`; drafted output stays production-blocked.

## Delivered
- `GET /v1/evaluation/identity` (+ settings guard, UUID check), `bootstrap-tenant --tenant-id`; OpenAPI regenerated (additive: 1 path, 1 schema).
- API image includes `fixtures/drafts` (`PATTERN_DRAFTS_DIR`); compose/`.env.example`/`atelier.sh` evaluation wiring (mock AI, organisation UUID, re-point after restore, `PATTERN_BUILD_FROM_SOURCE=1`); `docker-compose.build.yml`; `.dockerignore`; `deploy/scripts/atelier-eval.ps1`.
- Web: `detectEvaluation()` (strict shape check, never throws, falls back to demo), live services with project creation; **New project** form.
- `tools/drill/drill.py evaluation` and two CI drill steps (after install and after restore).

## Evidence (local)
- API 224 passed (8 new) on PostgreSQL 16; AI orchestrator 61 passed; ruff, mypy clean. Web 49 tests (4 new), `tsc`, production build OK.
- Local evaluation server + **production** web build: organisation detected → New project "Riya - skirt" → description read (four values quoted, belt overlap asked) → confirmed → kernel drafted gore + waistbelt, downloads offered. `drill.py evaluation` passed against the same server.
- PowerShell launcher not executed here (no PowerShell in the build environment); it is exercised on the owner's laptop.
