# ISSUE_PACKET — SPIKE-004

- **Issue:** SPIKE-004 — Live evaluation install on the owner's laptop
- **Trigger:** Product Owner instruction 2026-10-12 ("do it") to run the prompt-to-pattern flow live on their Windows laptop with Docker Desktop.
- **Decision:** D-0023. **Risks:** R-0009 (no identity provider; evaluation identity is localhost-only and never used in production).

## Scope
1. API: `GET /v1/evaluation/identity`, 404 unless `environment=evaluation`, `dev_header` identity and `PATTERN_EVALUATION_TENANT_ID` (UUID) are set; settings refuse the tenant setting anywhere else. `ops bootstrap-tenant --tenant-id`.
2. Deploy: API image carries the garment-draft catalogue; compose passes the evaluation organisation to migrate (bootstrap) and API; `atelier.sh install --evaluation` sets mock AI + a new organisation UUID; restore re-points the setting at the restored organisation; `.dockerignore`; build-from-source override; Windows launcher `atelier-eval.ps1` (start/stop/status/logs/delete).
3. Web: production builds (not desktop) detect the evaluation identity and run live, else the read-only demo; **New project** on live installs.
4. CI drill: the evaluation UI flow (identity → project → garment intake → draft) after install and after restore.

## Out of scope
Identity provider (R-0009), real AI provider (R-0016), released/pushed images.

## Acceptance
API/web unit tests; local end-to-end through the production web build; CI drill green.
