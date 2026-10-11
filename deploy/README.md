# Private "Atelier" edition (Phase 1 pilot)

Status: `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`. One organisation per installation;
the schema stays tenant-safe (M4-140). Same API, migrations and contracts as SaaS.

## Services

| Service | Image | Notes |
|---|---|---|
| `postgres` | `pgvector/pgvector:0.8.2-pg18` | data in the `pgdata` volume |
| `migrate` | API image | one-shot: migrations, least-privilege API login role, organisation |
| `api` | `deploy/docker/api.Dockerfile` | FastAPI + pinned Rust kernel CLI; objects in the `artifacts` volume |
| `web` | `deploy/docker/web.Dockerfile` | static UI + reverse proxy to `/v1`; the only published port |

Deviations from the Phase 1 Compose list (recorded as D-0018): no Redis (no queue
consumer exists yet), no MinIO (the artifact store is a filesystem volume behind the
same `ObjectStore` interface), and the AI orchestrator runs in-process in the API
(D-0016) with `PATTERN_AI_MODE=disabled` by default.

## Commands

```bash
deploy/scripts/atelier.sh preflight            # Docker, architecture, memory, disk, port
deploy/scripts/atelier.sh install --evaluation # localhost only, development identity — no customer data
PATTERN_OIDC_ISSUER=https://idp.example PATTERN_OIDC_AUDIENCE=pattern-cad \
PATTERN_OIDC_JWKS_HOST_FILE=/etc/pattern/jwks.json deploy/scripts/atelier.sh install
deploy/scripts/atelier.sh status
deploy/scripts/atelier.sh backup               # paired DB dump + objects + inventory, checksummed
deploy/scripts/atelier.sh restore deploy/compose/backups/<stamp>
deploy/scripts/atelier.sh upgrade              # verified backup first, then migrate and restart
deploy/scripts/atelier.sh uninstall            # keeps data, secrets and backups
deploy/scripts/atelier.sh uninstall --delete-data   # typed confirmation required
```

Secrets are generated locally into `deploy/compose/secrets/` (directory 0700; files
0644 so the non-root containers can read their bind mounts) and never
printed. The script never installs software or uses `sudo`. On Windows use WSL 2 with
Docker Desktop.

## Known limitations

* The web UI runs in demonstration mode until an identity provider is chosen (R-0009);
  the API is fully functional with OIDC (or development headers in evaluation mode).
* Production manifests must pin image digests from the release job (P1-055).
