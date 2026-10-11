# ISSUE_PACKET — P1-054

1. **Objective** — Private edition packaging and lifecycle: Compose file, API and web images, an operator script for preflight, install, status, backup, restore, upgrade and uninstall, and operator commands for migration, roles, organisation bootstrap, inventory and object verification. Phase 1 / Sprint 6 / M5. Risk: High.
2. **Controlling requirements** — Phase 1 'Private Compose' (health checks, named volumes, locally generated secrets, paired database/object backups, AI mock/disabled) and 'Installer safety' (check runtime, architecture, virtualisation, ports, memory, disk; no silent privileged installs; uninstall preserves data by default; production manifests pin digests), M4-140 (private parity), FND-020 (`make private-up/private-down/compose-check`).
3. **Dependencies** — P1-003, P1-007, P1-034.
4. **Allowed paths** — `deploy/**`, `services/api/src/pattern_api/ops.py`, `services/api/tests/test_ops.py`, `Makefile`, `.gitignore`, docs/registers.
5. **Forbidden changes** — No Redis/MinIO (D-0018); no signed installers (P1-056/057); no TLS termination (operator's reverse proxy); web UI stays in demonstration mode until the identity provider is chosen (R-0009).
6. **Contracts and schemas** — Compose services `postgres`, `migrate` (one-shot), `api`, `web`; Docker secrets `db_admin_password`, `db_api_password`; volumes `pgdata`, `artifacts`; backup layout `backups/<UTC stamp>/{database.dump, artifacts.tar, inventory.json, manifest.json}` (`atelier-backup/0.1`, SHA-256 per file); `python -m pattern_api.ops migrate|ensure-api-role|bootstrap-tenant|add-member|inventory|verify-store`.
7. **Fixtures** — None (drill data is created by the drill, P1-058).
8. **Implementation approach** — API image builds the kernel CLI with the pinned toolchain and runs as a non-root user with no compilers; API connects as a least-privilege login role that can only `SET ROLE pattern_app`; only the web port is published, on 127.0.0.1 by default; OIDC settings are mandatory unless `--evaluation`; upgrade always takes and verifies a backup first; restore verifies checksums, restores database and objects, reruns migrations and compares the inventory digest and object checksums before reopening; uninstall deletes data only after a typed confirmation.
9. **Tests** — `test_ops.py`: least-privilege role creation and password policy, idempotent organisation bootstrap, OIDC member mapping, inventory changes, object verification detects tampering, CLI exit code. Script: `bash -n`; Compose: `docker compose config`. End-to-end run: P1-058 drill workflow.
10. **Commands that must pass** — `pytest services/api/tests/test_ops.py`, ruff, mypy, `bash -n deploy/scripts/atelier.sh`, `make compose-check`.
11. **Security/privacy impact** — Secrets 0600, never printed, gitignored; localhost binding by default; dev-header identity refused in `production` and only reachable on localhost in evaluation mode.
12. **Migration impact** — None.
13. **Rollback** — Revert commit; installed sites roll back by `atelier.sh restore <backup>` with the previous image pinned.
14. **Stop conditions** — Docker Hub is not reachable from the build container, so images were not built here; the images/drill workflows build and exercise them on GitHub.
15. **Required completion evidence** — COMPLETION_REPORT.md.
