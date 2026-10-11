"""P1-035: desktop revision sync, visible branches and resolution — across two tenants."""

from __future__ import annotations

import hashlib
import uuid

import psycopg
import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.settings import AuthMode, Settings

TENANT_A, TENANT_B = uuid.uuid4(), uuid.uuid4()
ALICE, BOB, SVC, VIEWER = (uuid.uuid4() for _ in range(4))
MEDIA = "application/vnd.pattern-cad.pattx"


def h(actor: uuid.UUID, roles: str = "pattern_maker", tenant: uuid.UUID = TENANT_A) -> dict[str, str]:
    return {"X-Tenant-Id": str(tenant), "X-Actor-Id": str(actor), "X-Roles": roles}


@pytest.fixture(scope="module")
def client(database_url: str, kernel_cli: str, tmp_path_factory: pytest.TempPathFactory) -> TestClient:
    with psycopg.connect(database_url, autocommit=True) as c:
        for t in (TENANT_A, TENANT_B):
            c.execute("INSERT INTO pattern.tenants VALUES (%s, %s, %s)", (t, f"t-{t.hex[:8]}", "Tenant"))
    s = Settings(
        auth_mode=AuthMode.DEV_HEADER,
        database_url=database_url,
        artifact_store_dir=str(tmp_path_factory.mktemp("sync-objects")),
        kernel_cli=kernel_cli,
    )
    return TestClient(create_app(s), raise_server_exceptions=False)


def project(client: TestClient, tenant: uuid.UUID = TENANT_A) -> uuid.UUID:
    r = client.post(
        "/v1/projects",
        json={"name": "Sync", "garment_family": "trouser", "synthetic": True},
        headers=h(ALICE, tenant=tenant),
    )
    return uuid.UUID(r.json()["project_id"])


def push(client, pid, data, parent, actor=ALICE, roles="pattern_maker", tenant=TENANT_A, resolves=None):
    headers = {
        **h(actor, roles, tenant),
        "Content-Type": MEDIA,
        "X-Content-SHA256": hashlib.sha256(data).hexdigest(),
        "X-Expected-Parent": str(parent) if parent else "none",
    }
    if resolves:
        headers["X-Resolves-Heads"] = ",".join(str(r) for r in resolves)
    return client.post(f"/v1/sync/projects/{pid}/push", content=data, headers=headers)


def state(client, pid, cursor=None, actor=ALICE, tenant=TENANT_A, roles="pattern_maker"):
    params = {"cursor": cursor} if cursor else {}
    return client.get(f"/v1/sync/projects/{pid}/state", params=params, headers=h(actor, roles, tenant))


def test_linear_sync_with_cursor(client, make_package):
    pid = project(client)
    r1, r2 = uuid.uuid4(), uuid.uuid4()
    a = push(client, pid, make_package(TENANT_A, pid, r1), None)
    assert a.status_code == 201 and a.json()["heads"] == [str(r1)] and a.json()["diverged"] is False
    s0 = state(client, pid).json()
    assert [r["revision_id"] for r in s0["revisions"]] == [str(r1)]
    b = push(client, pid, make_package(TENANT_A, pid, r2, parent=r1), r1, actor=SVC, roles="service_integration")
    assert b.status_code == 201 and b.json()["heads"] == [str(r2)]
    s1 = state(client, pid, cursor=s0["cursor"]).json()
    assert [r["revision_id"] for r in s1["revisions"]] == [str(r2)] and s1["diverged"] is False
    # Offline retry of an already-published revision is a replay, not a duplicate.
    again = push(client, pid, make_package(TENANT_A, pid, r2, parent=r1), r1)
    assert again.status_code == 200 and again.json()["replayed"] is True
    assert state(client, pid, cursor=s1["cursor"]).json()["revisions"] == []


def test_divergent_parents_create_visible_branch_and_resolution(client, make_package):
    pid = project(client)
    base, alice_rev, bob_rev, merged = (uuid.uuid4() for _ in range(4))
    push(client, pid, make_package(TENANT_A, pid, base), None)
    # Alice and Bob both edit offline from `base`.
    first = push(client, pid, make_package(TENANT_A, pid, alice_rev, parent=base), base)
    assert first.json()["branch_point"] is False
    second = push(client, pid, make_package(TENANT_A, pid, bob_rev, parent=base), base, actor=BOB)
    body = second.json()
    assert second.status_code == 201 and body["branch_point"] is True and body["diverged"] is True
    assert set(body["heads"]) == {str(alice_rev), str(bob_rev)}
    assert state(client, pid).json()["diverged"] is True
    # Bob merges on the desktop (domain commands) and pushes, resolving Alice's head.
    m = push(client, pid, make_package(TENANT_A, pid, merged, parent=bob_rev), bob_rev, actor=BOB, resolves=[alice_rev])
    assert m.status_code == 201 and m.json()["heads"] == [str(merged)] and m.json()["diverged"] is False
    # Nothing was deleted or merged server-side: all four revisions remain.
    assert len(state(client, pid).json()["revisions"]) == 4


def test_expected_parent_must_match_package(client, make_package):
    pid = project(client)
    base, child = uuid.uuid4(), uuid.uuid4()
    push(client, pid, make_package(TENANT_A, pid, base), None)
    r = push(client, pid, make_package(TENANT_A, pid, child, parent=base), None)
    assert r.status_code == 409 and r.json()["code"] == "parent_mismatch"
    no_header = client.post(
        f"/v1/sync/projects/{pid}/push",
        content=b"x",
        headers={**h(ALICE), "Content-Type": MEDIA, "X-Content-SHA256": "0" * 64},
    )
    assert no_header.json()["code"] == "expected_parent_required"
    bad = push(client, pid, make_package(TENANT_A, pid, uuid.uuid4(), parent=base), base, resolves=[uuid.uuid4()])
    assert bad.json()["code"] == "invalid_resolution"


def test_two_tenants_and_revocation(client, make_package):
    pid_a, pid_b = project(client), project(client, TENANT_B)
    rb = uuid.uuid4()
    assert push(client, pid_b, make_package(TENANT_B, pid_b, rb), None, tenant=TENANT_B).status_code == 201
    # Tenant A cannot read B's sync state nor push into B's project.
    assert state(client, pid_b).status_code == 404
    assert push(client, pid_b, make_package(TENANT_A, pid_b, uuid.uuid4()), None).status_code == 404
    # A package minted for tenant B is refused in tenant A's project.
    r = push(client, pid_a, make_package(TENANT_B, pid_a, uuid.uuid4()), None)
    assert r.json()["code"] == "package_identity_mismatch"
    # Revoked/insufficient roles cannot sync (viewer has no sync.revisions).
    assert state(client, pid_a, actor=VIEWER, roles="viewer").json()["code"] == "forbidden_action"
    assert (
        push(client, pid_a, make_package(TENANT_A, pid_a, uuid.uuid4()), None, actor=VIEWER, roles="viewer").json()[
            "code"
        ]
        == "forbidden_action"
    )


def test_rejected_head_drops_out(client, make_package, database_url):
    pid = project(client)
    base, side = uuid.uuid4(), uuid.uuid4()
    push(client, pid, make_package(TENANT_A, pid, base), None)
    push(client, pid, make_package(TENANT_A, pid, side), None)  # second root → two heads
    assert state(client, pid).json()["diverged"] is True
    with psycopg.connect(database_url, autocommit=True) as c:
        c.execute("UPDATE pattern.pattern_revisions SET status = 'rejected' WHERE revision_id = %s", (side,))
    s = state(client, pid).json()
    assert s["heads"] == [str(base)] and s["diverged"] is False
