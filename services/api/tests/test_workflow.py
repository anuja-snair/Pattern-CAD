"""P1-033: projects, revisions and approval workflow against a real database."""

from __future__ import annotations

import hashlib
import json
import uuid

import psycopg
import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.settings import AuthMode, Settings

TENANT_A, TENANT_B = uuid.uuid4(), uuid.uuid4()
MAKER, SME, SME2, VIEWER = (uuid.uuid4() for _ in range(4))


@pytest.fixture(scope="module")
def client(database_url: str) -> TestClient:
    with psycopg.connect(database_url, autocommit=True) as c:
        for t in (TENANT_A, TENANT_B):
            c.execute("INSERT INTO pattern.tenants VALUES (%s, %s, %s)", (t, f"t-{t.hex[:8]}", "Tenant"))
    app = create_app(Settings(auth_mode=AuthMode.DEV_HEADER, database_url=database_url))
    return TestClient(app, raise_server_exceptions=False)


def h(actor: uuid.UUID, roles: str, tenant: uuid.UUID = TENANT_A) -> dict[str, str]:
    return {"X-Tenant-Id": str(tenant), "X-Actor-Id": str(actor), "X-Roles": roles}


def seed_revision(
    database_url: str, project_id: str, synthetic: bool, tenant=TENANT_A, candidate: bool = True
) -> tuple[str, str]:
    """Insert an artifact + working revision directly (upload API arrives in P1-034)."""
    rid, aid = uuid.uuid4(), uuid.uuid4()
    sha = hashlib.sha256(rid.bytes).hexdigest()
    with psycopg.connect(database_url, autocommit=True) as c:
        c.execute(
            "INSERT INTO pattern.artifacts (tenant_id, artifact_id, sha256, media_type, size_bytes,"
            " object_key, created_by)"
            " VALUES (%s,%s,%s,'application/vnd.pattx',1,%s,%s)",
            (tenant, aid, sha, f"k/{aid}", MAKER),
        )
        c.execute(
            "INSERT INTO pattern.pattern_revisions (tenant_id, revision_id, project_id, artifact_id,"
            " restriction_labels, engine_version, tolerance_profile, summary, created_by)"
            " VALUES (%s,%s,%s,%s,%s,'t','SYNTHETIC_DEV@1',%s,%s)",
            (
                tenant,
                rid,
                project_id,
                aid,
                ["SYNTHETIC_NOT_FOR_PRODUCTION"] if synthetic else [],
                json.dumps({"production_candidate": candidate}),
                MAKER,
            ),
        )
    return str(rid), sha


def create(client, name="Trouser order", synthetic=False, tenant=TENANT_A) -> dict:
    r = client.post(
        "/v1/projects",
        json={"name": name, "garment_family": "trouser", "synthetic": synthetic},
        headers=h(MAKER, "pattern_maker", tenant),
    )
    assert r.status_code == 201, r.text
    return r.json()


def move(client, pid, rid, to, sha, actor, roles, key=None):
    return client.post(
        f"/v1/projects/{pid}/revisions/{rid}/transitions",
        json={"to": to, "artifact_sha256": sha},
        headers={**h(actor, roles), "Idempotency-Key": key or uuid.uuid4().hex},
    )


def test_create_list_paginate_and_tenant_isolation(client):
    ids = [create(client, f"P{i}")["project_id"] for i in range(5)]
    create(client, "Other tenant", tenant=TENANT_B)
    seen, cursor = [], None
    while True:
        r = client.get(
            "/v1/projects",
            params={"limit": 2, **({"cursor": cursor} if cursor else {})},
            headers=h(VIEWER, "viewer"),
        )
        body = r.json()
        seen += [p["project_id"] for p in body["items"]]
        cursor = body["next_cursor"]
        if not cursor:
            break
    assert set(ids) <= set(seen) and "Other tenant" not in str(seen)
    other = client.get("/v1/projects", headers=h(VIEWER, "viewer", TENANT_B)).json()["items"][0]["project_id"]
    assert client.get(f"/v1/projects/{other}", headers=h(VIEWER, "viewer")).json()["code"] == "not_found"
    assert (
        client.get("/v1/projects", params={"cursor": "%%%"}, headers=h(VIEWER, "viewer")).json()["code"]
        == "invalid_cursor"
    )


def test_viewer_cannot_create_and_if_match_is_enforced(client):
    r = client.post("/v1/projects", json={"name": "x", "garment_family": "trouser"}, headers=h(VIEWER, "viewer"))
    assert r.json()["code"] == "forbidden_action"
    pid = create(client)["project_id"]
    g = client.get(f"/v1/projects/{pid}", headers=h(VIEWER, "viewer"))
    etag = g.headers["ETag"]
    assert (
        client.patch(f"/v1/projects/{pid}", json={"name": "N"}, headers=h(MAKER, "pattern_maker")).json()["code"]
        == "precondition_required"
    )
    ok = client.patch(
        f"/v1/projects/{pid}",
        json={"name": "Renamed"},
        headers={**h(MAKER, "pattern_maker"), "If-Match": etag},
    )
    assert ok.status_code == 200 and ok.headers["ETag"] != etag
    stale = client.patch(
        f"/v1/projects/{pid}",
        json={"name": "Lost update"},
        headers={**h(MAKER, "pattern_maker"), "If-Match": etag},
    )
    assert stale.status_code == 412


def test_full_approval_flow_with_separation_of_duties(client, database_url):
    pid = create(client)["project_id"]
    rid, sha = seed_revision(database_url, pid, synthetic=False)
    assert move(client, pid, rid, "approved", sha, MAKER, "pattern_maker").json()["code"] == "forbidden_action"
    assert move(client, pid, rid, "approved", sha, SME, "pattern_sme").json()["code"] == "illegal_transition"
    assert move(client, pid, rid, "submitted", "0" * 64, MAKER, "pattern_maker").json()["code"] == "checksum_mismatch"
    assert move(client, pid, rid, "submitted", sha, MAKER, "pattern_maker").json()["status"] == "submitted"
    # A person holding both roles still cannot approve their own submission.
    r = move(client, pid, rid, "approved", sha, MAKER, "pattern_maker,pattern_sme")
    assert r.status_code == 403 and r.json()["code"] == "separation_of_duties"
    assert move(client, pid, rid, "approved", sha, SME, "pattern_sme").json()["status"] == "approved"
    assert move(client, pid, rid, "production_ready", sha, SME2, "pattern_sme").json()["status"] == "production_ready"
    with psycopg.connect(database_url) as c:
        decisions = [
            r[0]
            for r in c.execute(
                "SELECT decision FROM pattern.approvals WHERE revision_id = %s ORDER BY created_at",
                (rid,),
            )
        ]
        audits = c.execute(
            "SELECT count(*) FROM pattern.audit_events WHERE aggregate_id = %s AND result = 'success'", (rid,)
        ).fetchone()[0]
        outbox = c.execute("SELECT count(*) FROM pattern.outbox_events WHERE aggregate_id = %s", (rid,)).fetchone()[0]
    assert decisions == ["submitted", "approved", "production_ready"] and audits == outbox == 3


def test_synthetic_revision_can_never_be_production_ready(client, database_url):
    pid = create(client, synthetic=True)["project_id"]
    rid, sha = seed_revision(database_url, pid, synthetic=True)
    move(client, pid, rid, "submitted", sha, MAKER, "pattern_maker")
    move(client, pid, rid, "approved", sha, SME, "pattern_sme")
    r = move(client, pid, rid, "production_ready", sha, SME2, "pattern_sme")
    assert r.status_code == 409 and r.json()["code"] == "synthetic_restricted"


def test_idempotent_replay_and_conflict(client, database_url):
    pid = create(client)["project_id"]
    rid, sha = seed_revision(database_url, pid, synthetic=False)
    key = uuid.uuid4().hex
    a = move(client, pid, rid, "submitted", sha, MAKER, "pattern_maker", key).json()
    b = move(client, pid, rid, "submitted", sha, MAKER, "pattern_maker", key).json()
    assert a["approval_id"] == b["approval_id"] and b["replayed"] is True
    c = move(client, pid, rid, "rejected", sha, SME, "pattern_sme", key)
    assert c.status_code == 409 and c.json()["code"] == "idempotency_conflict"
    no_key = client.post(
        f"/v1/projects/{pid}/revisions/{rid}/transitions",
        json={"to": "approved", "artifact_sha256": sha},
        headers=h(SME, "pattern_sme"),
    )
    assert no_key.json()["code"] == "idempotency_key_required"


def test_cannot_transition_another_tenants_revision(client, database_url):
    pid_b = create(client, tenant=TENANT_B)["project_id"]
    rid, sha = seed_revision(database_url, pid_b, synthetic=False, tenant=TENANT_B)
    r = move(client, pid_b, rid, "submitted", sha, MAKER, "pattern_maker")
    assert r.status_code == 404
    revs = client.get(f"/v1/projects/{pid_b}/revisions", headers=h(VIEWER, "viewer"))
    assert revs.status_code == 404


def test_db_membership_directory(database_url):
    from pattern_api.auth import Principal
    from pattern_api.db import Database
    from pattern_api.db_directory import DbDirectory

    user = uuid.uuid4()
    with psycopg.connect(database_url, autocommit=True) as c:
        c.execute(
            "INSERT INTO pattern.users VALUES (%s, %s, %s, %s)",
            (user, "https://idp.test", "sub-1", "Ann"),
        )
        c.execute(
            "INSERT INTO pattern.tenant_memberships VALUES (%s, %s, 'pattern_maker')",
            (TENANT_A, user),
        )
        c.execute("INSERT INTO pattern.tenant_memberships VALUES (%s, %s, 'viewer')", (TENANT_A, user))
    d = DbDirectory(Database(database_url))
    m = d.resolve(Principal("https://idp.test", "sub-1"), TENANT_A)
    assert m is not None and m.user_id == user and m.roles == {"pattern_maker", "viewer"}
    assert d.resolve(Principal("https://idp.test", "sub-1"), TENANT_B) is None
    assert d.resolve(Principal("https://other-idp.test", "sub-1"), TENANT_A) is None


def test_release_requires_a_passing_production_report(client, database_url):
    pid = create(client)["project_id"]
    rid, sha = seed_revision(database_url, pid, synthetic=False, candidate=False)
    move(client, pid, rid, "submitted", sha, MAKER, "pattern_maker")
    move(client, pid, rid, "approved", sha, SME, "pattern_sme")
    r = move(client, pid, rid, "production_ready", sha, SME2, "pattern_sme")
    assert r.status_code == 409 and r.json()["code"] == "validation_required"
    v = client.get(f"/v1/projects/{pid}/revisions/{rid}/validation", headers=h(VIEWER, "viewer")).json()
    assert v["production_candidate"] is False and v["report"] is None
