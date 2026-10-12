"""Operator commands for private installs and drills (P1-054, P1-058).

usage: python -m pattern_api.ops <command> [options]   (admin DSN in PATTERN_ADMIN_DATABASE_URL)

  migrate                         apply pending migrations (immutable ledger)
  ensure-api-role --password-file  create/update the least-privilege login role
  bootstrap-tenant --slug --name [--tenant-id]   create the single private-edition organisation (idempotent)
  add-member --tenant --issuer --subject --name --roles   map an OIDC identity to roles
  inventory                       counts + digest of revisions/artifacts/approvals (drill comparison)
  verify-store --store-dir         every artifact row has its object with the right SHA-256

Output is one JSON document. No secret or body data is printed.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import sys
import uuid
from typing import Any

import psycopg
from psycopg import sql

from .storage import object_key

APP_ROOT = pathlib.Path(os.environ.get("PATTERN_APP_ROOT", pathlib.Path(__file__).resolve().parents[4]))


def _admin() -> str:
    dsn = os.environ.get("PATTERN_ADMIN_DATABASE_URL", "")
    if not dsn:
        raise SystemExit("PATTERN_ADMIN_DATABASE_URL is required")
    return dsn


def migrate() -> dict[str, Any]:
    sys.path.insert(0, str(APP_ROOT / "tools" / "db"))
    import migrate as m  # type: ignore[import-not-found]  # noqa: PLC0415

    applied = m.migrate(_admin(), APP_ROOT / "migrations")
    return {"applied": applied}


def ensure_api_role(password_file: str, role: str = "pattern_api") -> dict[str, Any]:
    password = pathlib.Path(password_file).read_text(encoding="utf-8").strip()
    if len(password) < 24:
        raise SystemExit("API database password must be at least 24 characters")
    with psycopg.connect(_admin(), autocommit=True) as c:
        exists = c.execute("SELECT 1 FROM pg_roles WHERE rolname = %s", (role,)).fetchone() is not None
        ident = sql.Identifier(role)
        if not exists:
            c.execute(sql.SQL("CREATE ROLE {} LOGIN NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE").format(ident))
        c.execute(sql.SQL("ALTER ROLE {} WITH PASSWORD {}").format(ident, sql.Literal(password)))
        c.execute(sql.SQL("GRANT pattern_app TO {}").format(ident))
    return {"role": role, "created": not exists}


def bootstrap_tenant(slug: str, name: str, tenant_id: str | None = None) -> dict[str, Any]:
    with psycopg.connect(_admin(), autocommit=True) as c:
        row = c.execute("SELECT tenant_id FROM pattern.tenants WHERE slug = %s", (slug,)).fetchone()
        if row is not None:
            return {"tenant_id": str(row[0]), "created": False}
        tid = uuid.UUID(tenant_id) if tenant_id else uuid.uuid4()
        c.execute("INSERT INTO pattern.tenants (tenant_id, slug, display_name) VALUES (%s,%s,%s)", (tid, slug, name))
        return {"tenant_id": str(tid), "created": True}


def add_member(tenant: str, issuer: str, subject: str, name: str, roles: list[str]) -> dict[str, Any]:
    with psycopg.connect(_admin(), autocommit=True) as c:
        row = c.execute(
            "SELECT user_id FROM pattern.users WHERE oidc_issuer = %s AND oidc_subject = %s", (issuer, subject)
        ).fetchone()
        uid = row[0] if row else uuid.uuid4()
        if row is None:
            c.execute("INSERT INTO pattern.users VALUES (%s,%s,%s,%s)", (uid, issuer, subject, name))
        for r in roles:
            c.execute(
                "INSERT INTO pattern.tenant_memberships VALUES (%s,%s,%s) ON CONFLICT DO NOTHING", (tenant, uid, r)
            )
    return {"user_id": str(uid), "roles": sorted(roles)}


def inventory() -> dict[str, Any]:
    out: dict[str, Any] = {}
    with psycopg.connect(_admin()) as c:
        for t in (
            "tenants",
            "projects",
            "pattern_revisions",
            "artifacts",
            "approvals",
            "audit_events",
            "body_profiles",
        ):
            out[t] = c.execute(sql.SQL("SELECT count(*) FROM pattern.{}").format(sql.Identifier(t))).fetchone()[0]  # type: ignore[index]
        rows = c.execute(
            "SELECT r.revision_id::text, r.status, a.sha256 FROM pattern.pattern_revisions r"
            " JOIN pattern.artifacts a ON a.tenant_id = r.tenant_id AND a.artifact_id = r.artifact_id"
            " ORDER BY r.revision_id"
        ).fetchall()
        approvals = c.execute(
            "SELECT approval_id::text, decision, artifact_sha256 FROM pattern.approvals ORDER BY approval_id"
        ).fetchall()
    digest = hashlib.sha256(json.dumps([list(r) for r in rows] + [list(a) for a in approvals]).encode()).hexdigest()
    out["content_digest"] = digest
    return out


def verify_store(store_dir: str, tenant_id: str | None = None) -> dict[str, Any]:
    """Every registered artifact (optionally one tenant's) exists in the store with its digest."""
    root = pathlib.Path(store_dir)
    missing, corrupt, ok = [], [], 0
    sql = "SELECT tenant_id, sha256 FROM pattern.artifacts"
    params: tuple[Any, ...] = ()
    if tenant_id is not None:
        sql += " WHERE tenant_id = %s"
        params = (tenant_id,)
    with psycopg.connect(_admin()) as c:
        for tenant, sha in c.execute(sql + " ORDER BY tenant_id, sha256", params):
            p = root / object_key(tenant, sha)
            if not p.exists():
                missing.append(sha)
            elif hashlib.sha256(p.read_bytes()).hexdigest() != sha:
                corrupt.append(sha)
            else:
                ok += 1
    return {"ok": ok, "missing": missing, "corrupt": corrupt, "passed": not missing and not corrupt}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="pattern_api.ops")
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("migrate")
    p = sub.add_parser("ensure-api-role")
    p.add_argument("--password-file", required=True)
    p = sub.add_parser("bootstrap-tenant")
    p.add_argument("--slug", required=True)
    p.add_argument("--name", required=True)
    p.add_argument("--tenant-id", help="fixed organisation ID (evaluation installs); random if omitted")
    p = sub.add_parser("add-member")
    for flag in ("--tenant", "--issuer", "--subject", "--name", "--roles"):
        p.add_argument(flag, required=True)
    sub.add_parser("inventory")
    p = sub.add_parser("verify-store")
    p.add_argument("--store-dir", required=True)
    p.add_argument("--tenant")
    a = ap.parse_args(argv)
    if a.cmd == "migrate":
        out = migrate()
    elif a.cmd == "ensure-api-role":
        out = ensure_api_role(a.password_file)
    elif a.cmd == "bootstrap-tenant":
        out = bootstrap_tenant(a.slug, a.name, a.tenant_id)
    elif a.cmd == "add-member":
        out = add_member(a.tenant, a.issuer, a.subject, a.name, [r for r in a.roles.split(",") if r])
    elif a.cmd == "inventory":
        out = inventory()
    else:
        out = verify_store(a.store_dir, a.tenant)
    print(json.dumps(out, sort_keys=True))
    return 1 if out.get("passed") is False else 0


if __name__ == "__main__":
    raise SystemExit(main())
