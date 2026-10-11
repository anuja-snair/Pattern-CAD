"""Fixtures for database migration / RLS tests (P1-007).

Requires PATTERN_TEST_DATABASE_URL pointing at a PostgreSQL server where the
connecting role may CREATE DATABASE and roles (CI: pgvector/pgvector:0.8.2-pg18).
Each test session creates and drops a uniquely named database. If the variable is
unset the tests are skipped locally; CI sets PATTERN_REQUIRE_DB=1 to turn the
skip into a failure.
"""

from __future__ import annotations

import os
import pathlib
import sys
import uuid
from collections.abc import Iterator
from contextlib import contextmanager

import psycopg
import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "db"))
import migrate  # noqa: E402

ADMIN_URL = os.environ.get("PATTERN_TEST_DATABASE_URL")


@pytest.fixture(scope="session")
def db_url() -> Iterator[str]:
    if not ADMIN_URL:
        if os.environ.get("PATTERN_REQUIRE_DB") == "1":
            pytest.fail("PATTERN_TEST_DATABASE_URL is required in CI")
        pytest.skip("PATTERN_TEST_DATABASE_URL not set")
    name = f"pattern_test_{uuid.uuid4().hex[:12]}"
    with psycopg.connect(ADMIN_URL, autocommit=True) as admin:
        admin.execute(f'CREATE DATABASE "{name}"')
    params = conninfo_to_dict(ADMIN_URL)
    params["dbname"] = name
    url = make_conninfo(**params)
    migrate.migrate(url, ROOT / "migrations")
    yield url
    with psycopg.connect(ADMIN_URL, autocommit=True) as admin:
        admin.execute(f'DROP DATABASE "{name}" WITH (FORCE)')


@pytest.fixture
def owner(db_url: str) -> Iterator[psycopg.Connection]:
    with psycopg.connect(db_url, autocommit=True) as conn:
        yield conn


@pytest.fixture
def app_conn(db_url: str) -> Iterator[psycopg.Connection]:
    """Connection that acts as the least-privilege application role."""
    with psycopg.connect(db_url, autocommit=True) as conn:
        conn.execute("SET ROLE pattern_app")
        yield conn


@contextmanager
def tenant_tx(conn: psycopg.Connection, tenant: uuid.UUID | None, actor: uuid.UUID | None = None):
    """Run a transaction with SET LOCAL tenant/actor context, as the API will."""
    with conn.transaction():
        if tenant is not None:
            conn.execute("SELECT set_config('app.tenant_id', %s, true)", (str(tenant),))
        if actor is not None:
            conn.execute("SELECT set_config('app.actor_id', %s, true)", (str(actor),))
        yield conn
