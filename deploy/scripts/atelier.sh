#!/usr/bin/env bash
# Pattern CAD private "Atelier" edition — install, upgrade, backup, restore,
# status and uninstall (P1-054; M4-140, Phase 1 "Private Compose" and
# "Installer safety").
#
# Safety rules:
#   * checks runtime, architecture, virtualisation, ports, memory and disk first;
#   * never installs privileged software and never uses sudo;
#   * secrets are generated locally (0600) and never printed;
#   * upgrade always takes a verified backup first;
#   * uninstall keeps data unless --delete-data and a typed confirmation are given;
#   * database and object backups are taken together and verified as a pair.
set -euo pipefail
umask 077

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMPOSE_DIR="${PATTERN_COMPOSE_DIR:-$(cd "$HERE/../compose" && pwd)}"
BACKUP_ROOT="${PATTERN_BACKUP_DIR:-$COMPOSE_DIR/backups}"
MIN_MEMORY_MB="${PATTERN_MIN_MEMORY_MB:-4096}"
MIN_DISK_MB="${PATTERN_MIN_DISK_MB:-10240}"
HEALTH_TIMEOUT_S="${PATTERN_HEALTH_TIMEOUT_S:-180}"

# Optional operator log (never contains secrets: only log/die messages and tool stderr).
if [ -n "${PATTERN_ATELIER_LOG:-}" ]; then exec 2> >(tee -a "$PATTERN_ATELIER_LOG" >&2); fi

log() { printf '[atelier] %s\n' "$*" >&2; }
die() { printf '[atelier] ERROR: %s\n' "$*" >&2; exit 1; }

# PATTERN_BUILD_FROM_SOURCE=1 builds the images from this checkout (no registry needed).
compose() {
  local files=(-f "$COMPOSE_DIR/docker-compose.yml")
  [ "${PATTERN_BUILD_FROM_SOURCE:-0}" = "1" ] && files+=(-f "$COMPOSE_DIR/docker-compose.build.yml")
  docker compose --project-directory "$COMPOSE_DIR" "${files[@]}" --env-file "$COMPOSE_DIR/.env" "$@"
}

env_get() { # read KEY from .env without sourcing it
  local key="$1"
  [ -f "$COMPOSE_DIR/.env" ] || return 0
  sed -n "s/^${key}=//p" "$COMPOSE_DIR/.env" | tail -n 1
}

usage() {
  cat <<'EOF'
usage: atelier.sh <command> [options]

  preflight                 check this machine (no changes)
  install [--evaluation]    generate secrets, write .env, start services
                            --evaluation: localhost only, development identity headers,
                            no OIDC (never for real customer data)
  status                    service health and data inventory
  backup                    paired database + object backup with checksums
  restore <backup-dir>      verify a backup, then replace current data with it
  upgrade                   verified backup, then pull/build images, migrate, restart
  uninstall [--delete-data] stop services; data and secrets are kept unless --delete-data

  PATTERN_BUILD_FROM_SOURCE=1 builds the images from this checkout instead of pulling them.
  Windows: deploy/scripts/atelier-eval.ps1 (evaluation install, builds from source).
EOF
}

# ---------------------------------------------------------------- preflight

preflight() {
  local failures=0
  command -v docker >/dev/null 2>&1 || { log "docker CLI not found (install Docker Engine/Desktop yourself; this script never installs software)"; return 1; }
  docker compose version >/dev/null 2>&1 || { log "docker compose v2 plugin not found"; failures=$((failures+1)); }
  if ! docker info >/dev/null 2>&1; then
    log "cannot reach the Docker daemon (is it running? is virtualisation enabled?)"; return 1
  fi
  local arch; arch="$(docker info --format '{{.Architecture}}' 2>/dev/null || uname -m)"
  case "$arch" in
    x86_64|amd64|aarch64|arm64) log "architecture: $arch (supported)" ;;
    *) log "architecture $arch is not supported (amd64 or arm64 only)"; failures=$((failures+1)) ;;
  esac
  local mem_bytes mem_mb
  mem_bytes="$(docker info --format '{{.MemTotal}}' 2>/dev/null || echo 0)"
  mem_mb=$((mem_bytes / 1048576))
  if [ "$mem_mb" -lt "$MIN_MEMORY_MB" ]; then
    log "Docker has ${mem_mb} MB memory; at least ${MIN_MEMORY_MB} MB is required"; failures=$((failures+1))
  else
    log "memory: ${mem_mb} MB"
  fi
  local free_mb
  free_mb="$(df -Pm "$COMPOSE_DIR" | awk 'NR==2 {print $4}')"
  if [ "${free_mb:-0}" -lt "$MIN_DISK_MB" ]; then
    log "only ${free_mb} MB free disk at $COMPOSE_DIR; at least ${MIN_DISK_MB} MB is required"; failures=$((failures+1))
  else
    log "disk: ${free_mb} MB free"
  fi
  local port="${PATTERN_HTTP_PORT:-$(env_get PATTERN_HTTP_PORT)}"; port="${port:-8080}"
  if compose ps --status running --quiet web 2>/dev/null | grep -q .; then
    log "port $port: in use by this installation"
  elif (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null; then
    log "port $port is already in use; set PATTERN_HTTP_PORT"; failures=$((failures+1))
  else
    log "port $port: free"
  fi
  command -v openssl >/dev/null 2>&1 || [ -r /dev/urandom ] || { log "no random source for secrets"; failures=$((failures+1)); }
  [ "$failures" -eq 0 ] || { log "$failures preflight check(s) failed"; return 1; }
  log "preflight passed"
}

# ---------------------------------------------------------------- install

random_secret() { # 48 url-safe characters
  if command -v openssl >/dev/null 2>&1; then openssl rand -base64 48 | tr -d '\n/+=' | cut -c1-48
  else head -c 64 /dev/urandom | base64 | tr -d '\n/+=' | cut -c1-48; fi
}

# Compose (non-swarm) secrets are bind mounts that keep host ownership and mode,
# and the containers run as their own non-root users (postgres, uid 10001). The
# files are therefore world-readable *inside* a 0700 directory owned by the
# installing user: other host users cannot traverse the directory, containers
# can read the mounted file.
write_secrets() {
  mkdir -p "$COMPOSE_DIR/secrets"; chmod 700 "$COMPOSE_DIR/secrets"
  for s in db_admin_password db_api_password; do
    if [ ! -s "$COMPOSE_DIR/secrets/$s" ]; then random_secret > "$COMPOSE_DIR/secrets/$s"; log "generated secret $s"; fi
    chmod 644 "$COMPOSE_DIR/secrets/$s"
  done
  [ -f "$COMPOSE_DIR/secrets/jwks.json" ] || { printf '{"keys": []}\n' > "$COMPOSE_DIR/secrets/jwks.json"; chmod 644 "$COMPOSE_DIR/secrets/jwks.json"; }
}

wait_healthy() {
  local deadline=$(( $(date +%s) + HEALTH_TIMEOUT_S ))
  local port; port="$(env_get PATTERN_HTTP_PORT)"; port="${port:-8080}"
  while [ "$(date +%s)" -lt "$deadline" ]; do
    if curl -fsS "http://127.0.0.1:${port}/health" >/dev/null 2>&1; then log "healthy at http://127.0.0.1:${port}/"; return 0; fi
    sleep 3
  done
  compose ps >&2 || true
  die "services did not become healthy within ${HEALTH_TIMEOUT_S}s"
}

new_uuid() {
  if [ -r /proc/sys/kernel/random/uuid ]; then cat /proc/sys/kernel/random/uuid
  elif command -v uuidgen >/dev/null 2>&1; then uuidgen | tr 'A-Z' 'a-z'
  else python3 -c 'import uuid; print(uuid.uuid4())'; fi
}

# Evaluation installs: the web UI acts in the organisation named by
# PATTERN_EVALUATION_TENANT_ID. After a restore the database's organisation is
# the backed-up one, so point the setting at it (looked up by slug).
repoint_evaluation_tenant() {
  [ -n "$(env_get PATTERN_EVALUATION_TENANT_ID)" ] || return 0
  local slug; slug="$(env_get PATTERN_TENANT_SLUG)"; slug="${slug:-atelier}"
  local tid; tid="$(ops bootstrap-tenant --slug "$slug" --name "$slug" | sed -n 's/.*"tenant_id": *"\([0-9a-f-]*\)".*/\1/p')"
  [ -n "$tid" ] || die "could not find the restored organisation"
  sed -i.bak "s/^PATTERN_EVALUATION_TENANT_ID=.*/PATTERN_EVALUATION_TENANT_ID=${tid}/" "$COMPOSE_DIR/.env"
  rm -f "$COMPOSE_DIR/.env.bak"
  log "evaluation organisation set to the restored one"
}

install() {
  local evaluation=0
  [ "${1:-}" = "--evaluation" ] && evaluation=1
  preflight
  if [ -f "$COMPOSE_DIR/.env" ]; then
    log "existing installation found; keeping its .env and secrets (use upgrade to update)"
  else
    cp "$COMPOSE_DIR/.env.example" "$COMPOSE_DIR/.env"
    if [ "$evaluation" -eq 1 ]; then
      log "EVALUATION MODE: development identity headers, localhost only — not for customer data"
      sed -i.bak -e 's/^PATTERN_API_ENV=.*/PATTERN_API_ENV=evaluation/' \
                 -e 's/^PATTERN_API_AUTH_MODE=.*/PATTERN_API_AUTH_MODE=dev_header/' \
                 -e 's/^PATTERN_OIDC_JWKS_FILE=.*/PATTERN_OIDC_JWKS_FILE=/' \
                 -e 's/^PATTERN_BIND_ADDRESS=.*/PATTERN_BIND_ADDRESS=127.0.0.1/' \
                 -e 's/^PATTERN_AI_MODE=.*/PATTERN_AI_MODE=mock/' \
                 -e "s/^PATTERN_EVALUATION_TENANT_ID=.*/PATTERN_EVALUATION_TENANT_ID=$(new_uuid)/" "$COMPOSE_DIR/.env"
      rm -f "$COMPOSE_DIR/.env.bak"
    else
      [ -n "${PATTERN_OIDC_ISSUER:-}" ] && [ -n "${PATTERN_OIDC_AUDIENCE:-}" ] && [ -n "${PATTERN_OIDC_JWKS_HOST_FILE:-}" ] \
        || die "set PATTERN_OIDC_ISSUER, PATTERN_OIDC_AUDIENCE and PATTERN_OIDC_JWKS_HOST_FILE (or use --evaluation)"
      sed -i.bak -e "s#^PATTERN_OIDC_ISSUER=.*#PATTERN_OIDC_ISSUER=${PATTERN_OIDC_ISSUER}#" \
                 -e "s#^PATTERN_OIDC_AUDIENCE=.*#PATTERN_OIDC_AUDIENCE=${PATTERN_OIDC_AUDIENCE}#" \
                 -e "s#^PATTERN_OIDC_JWKS_HOST_FILE=.*#PATTERN_OIDC_JWKS_HOST_FILE=${PATTERN_OIDC_JWKS_HOST_FILE}#" "$COMPOSE_DIR/.env"
      rm -f "$COMPOSE_DIR/.env.bak"
    fi
    for k in PATTERN_API_IMAGE PATTERN_WEB_IMAGE PATTERN_HTTP_PORT; do
      if [ -n "${!k:-}" ]; then sed -i.bak "s#^${k}=.*#${k}=${!k}#" "$COMPOSE_DIR/.env"; rm -f "$COMPOSE_DIR/.env.bak"; fi
    done
    chmod 600 "$COMPOSE_DIR/.env"
  fi
  write_secrets
  compose up -d
  wait_healthy
}

# ---------------------------------------------------------------- backup / restore

admin_url_in_container() { printf 'postgresql://pattern_admin:%s@postgres:5432/pattern' "$(cat "$COMPOSE_DIR/secrets/db_admin_password")"; }

ops() { # run a pattern_api.ops command in a one-off API container
  compose run --rm --no-deps -T -e PATTERN_ADMIN_DATABASE_URL="$(admin_url_in_container)" \
    --entrypoint python api -m pattern_api.ops "$@"
}

sha_file() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }

backup() {
  local stamp dir
  stamp="$(date -u +%Y%m%dT%H%M%SZ)"
  dir="$BACKUP_ROOT/$stamp"
  mkdir -p "$dir"
  log "backing up to $dir"
  compose exec -T postgres pg_dump -U pattern_admin -d pattern --format=custom --no-owner > "$dir/database.dump"
  compose run --rm --no-deps -T --entrypoint tar api -C /data -cf - artifacts > "$dir/artifacts.tar"
  ops inventory > "$dir/inventory.json"
  {
    printf '{\n  "schema_version": "atelier-backup/0.1",\n  "created_at": "%s",\n' "$stamp"
    printf '  "api_image": "%s",\n' "$(env_get PATTERN_API_IMAGE)"
    printf '  "files": {\n'
    printf '    "database.dump": "%s",\n' "$(sha_file "$dir/database.dump")"
    printf '    "artifacts.tar": "%s",\n' "$(sha_file "$dir/artifacts.tar")"
    printf '    "inventory.json": "%s"\n  }\n}\n' "$(sha_file "$dir/inventory.json")"
  } > "$dir/manifest.json"
  log "backup complete: $(cat "$dir/inventory.json")"
  printf '%s\n' "$dir"
}

verify_backup() {
  local dir="$1" f want got
  [ -f "$dir/manifest.json" ] || die "$dir has no manifest.json"
  for f in database.dump artifacts.tar inventory.json; do
    want="$(sed -n "s/.*\"$f\": \"\([0-9a-f]\{64\}\)\".*/\1/p" "$dir/manifest.json")"
    got="$(sha_file "$dir/$f")"
    [ -n "$want" ] && [ "$want" = "$got" ] || die "backup file $f does not match its checksum"
  done
  log "backup $dir verified"
}

restore() {
  local dir="${1:-}"; [ -n "$dir" ] || die "usage: atelier.sh restore <backup-dir>"
  verify_backup "$dir"
  log "stopping API and web; restoring database and objects from $dir"
  compose stop web api
  compose up -d postgres
  compose exec -T postgres sh -c 'dropdb -U pattern_admin --if-exists --force pattern && createdb -U pattern_admin pattern'
  compose exec -T postgres pg_restore -U pattern_admin -d pattern --no-owner --exit-on-error < "$dir/database.dump"
  compose run --rm --no-deps -T --entrypoint sh api -c 'rm -rf /data/artifacts/* && tar -C /data -xf -' < "$dir/artifacts.tar"
  compose run --rm migrate >/dev/null
  local now; now="$(ops inventory)"
  local want; want="$(sed -n 's/.*"content_digest": "\([0-9a-f]*\)".*/\1/p' "$dir/inventory.json")"
  printf '%s' "$now" | grep -q "\"content_digest\": \"$want\"" || die "restored inventory differs from the backup"
  ops verify-store --store-dir /data/artifacts >/dev/null || die "restored objects failed verification"
  repoint_evaluation_tenant
  compose up -d
  wait_healthy
  log "restore verified: inventory and object checksums match the backup"
}

upgrade() {
  log "upgrade: taking a verified backup first"
  local dir; dir="$(backup)"; verify_backup "$dir"
  compose pull --ignore-buildable 2>/dev/null || true
  compose up -d --no-deps --force-recreate migrate
  compose up -d
  wait_healthy
  log "upgrade complete; rollback with: atelier.sh restore $dir (after pinning the previous images in .env)"
}

status() {
  compose ps
  ops inventory
}

uninstall() {
  if [ "${1:-}" = "--delete-data" ]; then
    local project; project="$(env_get PATTERN_COMPOSE_PROJECT)"; project="${project:-pattern-atelier}"
    printf 'This permanently deletes all patterns, revisions and secrets of "%s".\nType DELETE %s to continue: ' "$project" "$project" >&2
    local answer; read -r answer
    [ "$answer" = "DELETE $project" ] || die "confirmation did not match; nothing deleted"
    compose down --volumes --remove-orphans
    rm -rf "$COMPOSE_DIR/secrets" "$COMPOSE_DIR/.env"
    log "services, data volumes and secrets deleted (backups in $BACKUP_ROOT were kept)"
  else
    compose down --remove-orphans
    log "services stopped; data volumes, secrets and backups were kept"
  fi
}

cmd="${1:-}"; shift || true
case "$cmd" in
  preflight) preflight ;;
  install) install "$@" ;;
  status) status ;;
  backup) backup >/dev/null ;;
  restore) restore "$@" ;;
  upgrade) upgrade ;;
  uninstall) uninstall "$@" ;;
  ""|-h|--help|help) usage ;;
  *) usage; exit 2 ;;
esac
