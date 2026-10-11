"""P1-054/P1-058 operator commands against a real database."""

from __future__ import annotations

import pathlib
import uuid

import psycopg
import pytest
from pattern_api import ops
from pattern_api.storage import FilesystemObjectStore


@pytest.fixture
def admin(database_url: str, monkeypatch: pytest.MonkeyPatch) -> str:
    monkeypatch.setenv("PATTERN_ADMIN_DATABASE_URL", database_url)
    return database_url


def test_role_tenant_member_inventory_and_store(admin: str, tmp_path: pathlib.Path, capsys):
    pw = tmp_path / "pw"
    pw.write_text("x" * 32)
    assert ops.ensure_api_role(str(pw), role=f"api_{uuid.uuid4().hex[:8]}")["created"] is True
    short = tmp_path / "short"
    short.write_text("x")
    with pytest.raises(SystemExit):
        ops.ensure_api_role(str(short))
    slug = f"atelier-{uuid.uuid4().hex[:6]}"
    t = ops.bootstrap_tenant(slug, "Atelier")
    assert t["created"] and ops.bootstrap_tenant(slug, "Atelier") == {**t, "created": False}
    m = ops.add_member(t["tenant_id"], "https://idp.test", "sub-x", "Ann", ["pattern_maker", "viewer"])
    assert m["roles"] == ["pattern_maker", "viewer"]
    before = ops.inventory()
    store = FilesystemObjectStore(tmp_path / "objects")
    sha, key = store.put(uuid.UUID(t["tenant_id"]), b"package bytes")
    with psycopg.connect(admin, autocommit=True) as c:
        c.execute(
            "INSERT INTO pattern.artifacts (tenant_id, artifact_id, sha256, media_type, size_bytes, object_key,"
            " created_by) VALUES (%s,%s,%s,'application/x',13,%s,%s)",
            (t["tenant_id"], uuid.uuid4(), sha, key, uuid.uuid4()),
        )
    after = ops.inventory()
    assert after["artifacts"] == before["artifacts"] + 1
    assert ops.verify_store(str(tmp_path / "objects"), t["tenant_id"])["passed"] is True
    (tmp_path / "objects" / key).write_bytes(b"tampered")
    v = ops.verify_store(str(tmp_path / "objects"), t["tenant_id"])
    assert v["passed"] is False and v["corrupt"] == [sha]
    assert ops.main(["verify-store", "--store-dir", str(tmp_path / "objects"), "--tenant", t["tenant_id"]]) == 1
    assert '"passed": false' in capsys.readouterr().out
