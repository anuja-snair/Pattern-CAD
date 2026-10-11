"""P1-053 end to end: two offline desktops, queued sync, visible branch, merge — no work lost.

The desktop queue is the Rust `pattern_sync` store driven through
`pattern-kernel sync …`; this test plays the host that performs HTTP.
"""

from __future__ import annotations

import hashlib
import json
import pathlib
import subprocess
import uuid

import psycopg
import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.settings import AuthMode, Settings

TENANT = uuid.uuid4()
MAKER = uuid.uuid4()
MEDIA = "application/vnd.pattern-cad.pattx"


def h() -> dict[str, str]:
    return {"X-Tenant-Id": str(TENANT), "X-Actor-Id": str(MAKER), "X-Roles": "pattern_maker"}


@pytest.fixture(scope="module")
def client(database_url: str, kernel_cli: str, tmp_path_factory: pytest.TempPathFactory) -> TestClient:
    with psycopg.connect(database_url, autocommit=True) as c:
        c.execute("INSERT INTO pattern.tenants VALUES (%s, %s, %s)", (TENANT, f"t-{TENANT.hex[:8]}", "Tenant"))
    s = Settings(
        auth_mode=AuthMode.DEV_HEADER,
        database_url=database_url,
        artifact_store_dir=str(tmp_path_factory.mktemp("objects")),
        kernel_cli=kernel_cli,
    )
    return TestClient(create_app(s), raise_server_exceptions=False)


class Desktop:
    def __init__(self, cli: str, root: pathlib.Path, project: str) -> None:
        self.cli, self.root, self.project = cli, root, project

    def run(self, *args: str) -> dict:
        out = subprocess.run(  # noqa: S603 - test harness running the built kernel CLI
            [self.cli, "sync", str(self.root), str(TENANT), self.project, *args], capture_output=True, check=False
        )
        doc = json.loads(out.stdout)
        assert out.returncode == 0, doc
        return doc

    def drain(self, client: TestClient) -> list[str]:
        """Push everything that is ready; report each outcome to the queue."""
        done = []
        while True:
            out = self.root / "next.pattx"
            req = self.run("next", str(out))
            if req is None:
                return done
            data = out.read_bytes()
            r = client.post(
                f"/v1/sync/projects/{self.project}/push",
                content=data,
                headers={
                    **h(),
                    "Content-Type": MEDIA,
                    "X-Content-SHA256": hashlib.sha256(data).hexdigest(),
                    "X-Expected-Parent": req["expected_parent"],
                    **({"X-Resolves-Heads": req["resolves"]} if req["resolves"] else {}),
                },
            )
            body = r.json()
            if r.status_code in (200, 201):
                outcome = {
                    "outcome": "accepted",
                    "server_status": body["status"],
                    "branch_point": body["branch_point"],
                    "heads": body["heads"],
                }
            else:
                outcome = {"outcome": "refused", "http_status": r.status_code, "code": body["code"]}
            f = self.root / "outcome.json"
            f.write_text(json.dumps(outcome))
            self.run("complete", req["revision_id"], str(f))
            done.append(req["revision_id"])

    def pull(self, client: TestClient) -> dict:
        state = client.get(f"/v1/sync/projects/{self.project}/state", headers=h()).json()
        self.root.mkdir(parents=True, exist_ok=True)
        f = self.root / "state.json"
        f.write_text(json.dumps(state))
        status = self.run("remote", str(f))
        for rid in status["missing_remote_objects"]:
            data = client.get(f"/v1/projects/{self.project}/revisions/{rid}/artifact", headers=h()).content
            p = self.root / "dl.pattx"
            p.write_bytes(data)
            status = self.run("cache", rid, str(p))
        return status


def test_two_offline_desktops_branch_and_merge_without_losing_work(client, make_package, kernel_cli, tmp_path):
    pid = client.post(
        "/v1/projects", json={"name": "Sync", "garment_family": "trouser", "synthetic": True}, headers=h()
    ).json()["project_id"]
    a = Desktop(kernel_cli, tmp_path / "desktop-a", pid)
    b = Desktop(kernel_cli, tmp_path / "desktop-b", pid)
    r0, r1, r2, r3 = (uuid.uuid4() for _ in range(4))

    def save(desk: Desktop, rev: uuid.UUID, parent: uuid.UUID | None, resolves: str = "") -> None:
        p = desk.root / f"{rev}.pattx"
        desk.root.mkdir(parents=True, exist_ok=True)
        p.write_bytes(make_package(TENANT, uuid.UUID(pid), rev, parent))
        desk.run("enqueue", str(p), *([resolves] if resolves else []))

    # Desktop A works offline: base, then a child. Nothing is pushed yet.
    save(a, r0, None)
    save(a, r1, r0)
    assert a.run("status")["queued"] == 2
    assert a.drain(client) == [str(r0), str(r1)]  # parents first
    # Desktop B syncs the base, then edits offline from it.
    st = b.pull(client)
    assert st["missing_remote_objects"] == [] and st["heads"] == [str(r1)]
    save(b, r2, r0)
    b.drain(client)
    st = b.pull(client)
    assert st["diverged"] is True and set(st["heads"]) == {str(r1), str(r2)}
    # B merges through domain commands (here: a new revision on its head naming the other head).
    save(b, r3, r2, resolves=str(r1))
    b.drain(client)
    st = b.pull(client)
    assert st["heads"] == [str(r3)] and st["diverged"] is False
    # Every revision exists on the server, and each desktop still has all of its own work.
    revs = {r["revision_id"] for r in client.get(f"/v1/projects/{pid}/revisions", headers=h()).json()}
    assert revs == {str(r) for r in (r0, r1, r2, r3)}
    assert a.run("status")["synced"] == 2 and b.run("status")["synced"] == 2


def test_refused_push_is_kept_locally_as_a_conflict(client, make_package, kernel_cli, tmp_path):
    pid = client.post(
        "/v1/projects", json={"name": "Conflict", "garment_family": "trouser", "synthetic": True}, headers=h()
    ).json()["project_id"]
    d = Desktop(kernel_cli, tmp_path / "desktop", pid)
    d.root.mkdir(parents=True)
    # A revision whose parent the server has never seen.
    rev, ghost = uuid.uuid4(), uuid.uuid4()
    p = d.root / "r.pattx"
    p.write_bytes(make_package(TENANT, uuid.UUID(pid), rev, ghost))
    d.run("enqueue", str(p))
    d.drain(client)
    st = d.run("status")
    assert st["conflicts"] == [str(rev)] and st["queued"] == 0
    # The work is still cached locally.
    sha = hashlib.sha256(p.read_bytes()).hexdigest()
    assert (d.root / "objects" / f"{sha}.pattx").read_bytes() == p.read_bytes()
