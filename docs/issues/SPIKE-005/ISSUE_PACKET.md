# ISSUE_PACKET — SPIKE-005

- **Issue:** SPIKE-005 — Workstation mode (no Docker, no database)
- **Trigger:** Docker Desktop's engine would not start on the owner's Windows laptop; the Product Owner asked to run the platform locally with uvicorn (2026-10-13). **Decision:** D-0024.

## Scope
1. Extract the prompt-to-pattern core (catalogue, intake, drafting, response models) into `pattern_api.drafting`, used by both the control-plane routes and the workstation (OpenAPI unchanged).
2. `pattern_api.workstation`: single process serving the web UI, evaluation identity, project names (JSON file), garment drafts, intake and drafting; 127.0.0.1 only; Host header check; body cap; everything else answers `not_available`.
3. Windows: cross-compiled `pattern-kernel.exe`, `tools/workstation/package.sh`, `deploy/workstation/start-workstation.ps1` + double-click `.cmd`, pinned `requirements.txt`.

## Out of scope
Accounts, audit, revisions, approvals, multi-user — these remain in the control plane.

## Acceptance
Workstation tests; full Describe → draft flow in a browser against the workstation server; run on the owner's laptop.
