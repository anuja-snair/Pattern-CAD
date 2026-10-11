#!/usr/bin/env python3
"""Apply immutable SQL migrations in order (P1-007).

usage: migrate.py --database-url URL [--migrations DIR] [--check]

* Files are named NNNN_description.sql and applied in numeric order.
* Each file runs in one transaction together with its ledger row in
  pattern_migrations.applied (version, sha256).
* A previously applied file whose bytes changed is refused: migrations are
  immutable after shared deployment; corrections use a new migration.
* --check exits 1 if any migration is pending or modified (CI drift gate).
"""

from __future__ import annotations

import argparse
import hashlib
import pathlib
import re
import sys

import psycopg

NAME = re.compile(r"^(\d{4})_[a-z0-9_]+\.sql$")
ROOT = pathlib.Path(__file__).resolve().parents[2]
LEDGER = """
CREATE SCHEMA IF NOT EXISTS pattern_migrations;
CREATE TABLE IF NOT EXISTS pattern_migrations.applied (
  version     text PRIMARY KEY,
  filename    text NOT NULL,
  sha256      text NOT NULL,
  applied_at  timestamptz NOT NULL DEFAULT now()
);
"""


class MigrationError(RuntimeError):
    pass


def discover(directory: pathlib.Path) -> list[tuple[str, pathlib.Path, str]]:
    found = []
    for path in sorted(directory.glob("*.sql")):
        m = NAME.match(path.name)
        if not m:
            raise MigrationError(f"invalid migration filename: {path.name}")
        data = path.read_bytes()
        if re.search(rb"^\s*(BEGIN|COMMIT)\s*;", data, re.IGNORECASE | re.MULTILINE):
            raise MigrationError(f"{path.name}: must not contain BEGIN/COMMIT")
        found.append((m.group(1), path, hashlib.sha256(data).hexdigest()))
    versions = [v for v, _, _ in found]
    if len(set(versions)) != len(versions):
        raise MigrationError("duplicate migration version numbers")
    return found


def migrate(url: str, directory: pathlib.Path, check_only: bool = False) -> list[str]:
    """Apply pending migrations; return applied (or pending, if check_only) versions."""
    migrations = discover(directory)
    done: list[str] = []
    with psycopg.connect(url, autocommit=True) as conn:
        conn.execute(LEDGER)
        applied = dict(conn.execute("SELECT version, sha256 FROM pattern_migrations.applied"))
        for version, path, digest in migrations:
            if version in applied:
                if applied[version] != digest:
                    raise MigrationError(
                        f"{path.name}: checksum differs from applied migration (immutable)"
                    )
                continue
            done.append(version)
            if check_only:
                continue
            with conn.transaction():
                conn.execute(path.read_text(encoding="utf-8"))
                conn.execute(
                    "INSERT INTO pattern_migrations.applied (version, filename, sha256) "
                    "VALUES (%s, %s, %s)",
                    (version, path.name, digest),
                )
    return done


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--database-url", required=True)
    ap.add_argument("--migrations", default=str(ROOT / "migrations"))
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    try:
        versions = migrate(args.database_url, pathlib.Path(args.migrations), args.check)
    except MigrationError as exc:
        print(f"MIGRATION ERROR: {exc}", file=sys.stderr)
        return 1
    if args.check:
        print("pending: " + (", ".join(versions) or "none"))
        return 1 if versions else 0
    print("applied: " + (", ".join(versions) or "none (up to date)"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
