from __future__ import annotations

import pathlib
import uuid

import pytest
from pattern_ai.gateway import Gateway, TenantAiPolicy
from pattern_ai.mock_handlers import HANDLERS
from pattern_ai.providers import MockProvider
from pattern_ai.registry import MeasurementRegistry, StyleRegistry

ROOT = pathlib.Path(__file__).resolve().parents[3]
FIX = ROOT / "fixtures" / "mock_trouser"
POLICY = TenantAiPolicy(ai_enabled=True, allowed_providers=frozenset({"mock"}))


@pytest.fixture
def tenant() -> uuid.UUID:
    return uuid.uuid4()


@pytest.fixture
def gateway() -> Gateway:
    return Gateway([MockProvider(handlers=dict(HANDLERS))])


@pytest.fixture(scope="session")
def mreg() -> MeasurementRegistry:
    return MeasurementRegistry.load(FIX / "measurement_registry.json")


@pytest.fixture(scope="session")
def sreg() -> StyleRegistry:
    return StyleRegistry.load(FIX / "style_registry.json")


def fresh_database(prefix: str):  # type: ignore[no-untyped-def]
    """Create a migrated database; yields its URL and drops it afterwards."""
    import os
    import sys

    import psycopg
    from psycopg.conninfo import conninfo_to_dict, make_conninfo

    admin = os.environ.get("PATTERN_TEST_DATABASE_URL")
    if not admin:
        if os.environ.get("PATTERN_REQUIRE_DB") == "1":
            pytest.fail("PATTERN_TEST_DATABASE_URL is required in CI")
        pytest.skip("PATTERN_TEST_DATABASE_URL not set")
    sys.path.insert(0, str(ROOT / "tools" / "db"))
    import migrate  # noqa: PLC0415

    name = f"{prefix}_{uuid.uuid4().hex[:12]}"
    with psycopg.connect(admin, autocommit=True) as conn:
        conn.execute(f'CREATE DATABASE "{name}"')
    params = conninfo_to_dict(admin)
    params["dbname"] = name
    url = make_conninfo(**params)
    migrate.migrate(url, ROOT / "migrations")
    yield url
    with psycopg.connect(admin, autocommit=True) as conn:
        conn.execute(f'DROP DATABASE "{name}" WITH (FORCE)')


@pytest.fixture(scope="session")
def database_url():  # type: ignore[no-untyped-def]
    """Fresh migrated database (skips without a server; required in CI)."""
    yield from fresh_database("pattern_ai")
