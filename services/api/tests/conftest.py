from __future__ import annotations

import os
import pathlib
import re
import sys
import uuid
from collections.abc import Iterator

import psycopg
import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.settings import AuthMode, Settings
from psycopg.conninfo import conninfo_to_dict, make_conninfo

_IDS = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|[0-9a-f]{64}")


def content_only(value: object) -> str:
    """Text of an audit record with random ids and digests masked: they may contain
    any digits, so "no measurement value in the trail" checks must ignore them (R-0014)."""
    return _IDS.sub("<id>", str(value))


TENANT = "0b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01"
ACTOR = "6a1b0f6c-2d55-4a7e-8d61-0f3c9d8e7b02"


@pytest.fixture
def client() -> TestClient:
    return TestClient(create_app(Settings(auth_mode=AuthMode.DEV_HEADER)), raise_server_exceptions=False)


@pytest.fixture
def closed_client() -> TestClient:
    return TestClient(create_app(Settings()), raise_server_exceptions=False)


ROOT = pathlib.Path(__file__).resolve().parents[3]


@pytest.fixture(scope="session")
def database_url() -> Iterator[str]:
    """Fresh migrated database for API integration tests (skips without a server)."""
    admin = os.environ.get("PATTERN_TEST_DATABASE_URL")
    if not admin:
        if os.environ.get("PATTERN_REQUIRE_DB") == "1":
            pytest.fail("PATTERN_TEST_DATABASE_URL is required in CI")
        pytest.skip("PATTERN_TEST_DATABASE_URL not set")
    sys.path.insert(0, str(ROOT / "tools" / "db"))
    import migrate  # noqa: PLC0415

    name = f"pattern_api_{uuid.uuid4().hex[:12]}"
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
def kernel_cli() -> str:
    """Path to the `pattern-kernel` binary (crates/cli); built by CI before the DB job."""
    path = os.environ.get("PATTERN_KERNEL_CLI") or str(ROOT / "target" / "debug" / "pattern-kernel")
    if not os.path.isfile(path):
        if os.environ.get("PATTERN_REQUIRE_KERNEL") == "1":
            pytest.fail(f"kernel CLI not found at {path}")
        pytest.skip("kernel CLI not built (cargo build -p pattern_cli)")
    return path


@pytest.fixture(scope="session")
def make_package(kernel_cli: str, tmp_path_factory: pytest.TempPathFactory):  # type: ignore[no-untyped-def]
    """Synthetic .pattx bytes re-identified into a tenant/project/revision."""
    import subprocess  # noqa: PLC0415

    d = tmp_path_factory.mktemp("pkgs")

    def make(tenant: uuid.UUID, project: uuid.UUID, revision: uuid.UUID, parent: uuid.UUID | None = None) -> bytes:
        out = d / f"{revision}.pattx"
        args = [kernel_cli, "synthetic-package", "--tenant", str(tenant), "--project", str(project)]
        args += ["--revision", str(revision), "--out", str(out)]
        if parent is not None:
            args += ["--parent", str(parent)]
        subprocess.run(args, check=True)  # noqa: S603
        return out.read_bytes()

    return make
