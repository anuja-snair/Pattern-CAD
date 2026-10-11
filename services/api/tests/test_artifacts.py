"""P1-034: content-addressed artifact storage, kernel-verified upload, authorised download."""

from __future__ import annotations

import hashlib
import uuid

import psycopg
import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.settings import AuthMode, Settings
from pattern_api.storage import CorruptObjectError, FilesystemObjectStore, object_key

TENANT_A, TENANT_B = uuid.uuid4(), uuid.uuid4()
MAKER, SME, VIEWER = uuid.uuid4(), uuid.uuid4(), uuid.uuid4()
MEDIA = "application/vnd.pattern-cad.pattx"


def h(actor: uuid.UUID, roles: str, tenant: uuid.UUID = TENANT_A) -> dict[str, str]:
    return {"X-Tenant-Id": str(tenant), "X-Actor-Id": str(actor), "X-Roles": roles}


@pytest.fixture(scope="module")
def store_dir(tmp_path_factory: pytest.TempPathFactory) -> str:
    return str(tmp_path_factory.mktemp("objects"))


@pytest.fixture(scope="module")
def client(database_url: str, kernel_cli: str, store_dir: str) -> TestClient:
    with psycopg.connect(database_url, autocommit=True) as c:
        for t in (TENANT_A, TENANT_B):
            c.execute("INSERT INTO pattern.tenants VALUES (%s, %s, %s)", (t, f"t-{t.hex[:8]}", "Tenant"))
    s = Settings(
        auth_mode=AuthMode.DEV_HEADER,
        database_url=database_url,
        artifact_store_dir=store_dir,
        kernel_cli=kernel_cli,
        max_artifact_bytes=4 * 1_048_576,
    )
    return TestClient(create_app(s), raise_server_exceptions=False)


def project(client: TestClient, tenant: uuid.UUID = TENANT_A, synthetic: bool = True) -> uuid.UUID:
    r = client.post(
        "/v1/projects",
        json={"name": "Upload test", "garment_family": "trouser", "synthetic": synthetic},
        headers=h(MAKER, "pattern_maker", tenant),
    )
    assert r.status_code == 201, r.text
    return uuid.UUID(r.json()["project_id"])


def upload(client, pid, data, actor=MAKER, roles="pattern_maker", tenant=TENANT_A, sha=None, media=MEDIA):
    headers = {**h(actor, roles, tenant), "Content-Type": media}
    if sha != "omit":
        headers["X-Content-SHA256"] = sha or hashlib.sha256(data).hexdigest()
    return client.post(f"/v1/projects/{pid}/revisions", content=data, headers=headers)


def test_filesystem_store_is_content_addressed_tenant_prefixed_and_verified(tmp_path):
    s = FilesystemObjectStore(tmp_path)
    sha, key = s.put(TENANT_A, b"abc")
    assert key == object_key(TENANT_A, sha) and key.startswith(f"tenants/{TENANT_A}/sha256/")
    assert s.put(TENANT_A, b"abc") == (sha, key)  # idempotent
    assert s.get(TENANT_A, sha) == b"abc"
    with pytest.raises(FileNotFoundError):
        s.get(TENANT_B, sha)  # never deduplicated across tenants
    (tmp_path / key).write_bytes(b"tampered")
    with pytest.raises(CorruptObjectError):
        s.get(TENANT_A, sha)
    s.put(TENANT_A, b"abc")  # rewriting repairs a corrupt object
    assert s.get(TENANT_A, sha) == b"abc"
    with pytest.raises(ValueError):
        object_key(TENANT_A, "../../etc/passwd")


def test_upload_verify_store_and_download(client, make_package, database_url, store_dir):
    pid = project(client)
    rid = uuid.uuid4()
    data = make_package(TENANT_A, pid, rid)
    r = upload(client, pid, data)
    assert r.status_code == 201, r.text
    body = r.json()
    assert body["revision_id"] == str(rid) and body["status"] == "working" and body["replayed"] is False
    assert body["restriction_labels"] == ["SYNTHETIC_NOT_FOR_PRODUCTION"]
    assert r.headers["X-Restriction-Labels"] == "SYNTHETIC_NOT_FOR_PRODUCTION"
    sha = hashlib.sha256(data).hexdigest()
    assert body["artifact_sha256"] == sha
    # Idempotent replay of the same revision.
    again = upload(client, pid, data)
    assert again.status_code == 200 and again.json()["replayed"] is True
    # Download by a viewer returns the identical verified bytes.
    d = client.get(f"/v1/projects/{pid}/revisions/{rid}/artifact", headers=h(VIEWER, "viewer"))
    assert d.status_code == 200 and d.content == data and d.headers["X-Content-SHA256"] == sha
    assert d.headers["Cache-Control"] == "private, no-store"
    with psycopg.connect(database_url) as c:
        n_art = c.execute("SELECT count(*) FROM pattern.artifacts WHERE sha256 = %s", (sha,)).fetchone()[0]
        n_audit = c.execute(
            "SELECT count(*) FROM pattern.audit_events WHERE aggregate_id = %s AND action = 'revision.uploaded'",
            (rid,),
        ).fetchone()[0]
        summary = c.execute("SELECT summary FROM pattern.pattern_revisions WHERE revision_id = %s", (rid,)).fetchone()[
            0
        ]
    assert n_art == 1 and n_audit == 1 and summary["package_validation"] == "kernel"
    # P1-051: the kernel's production report is stored with the revision and served.
    assert summary["production_candidate"] is True and len(summary["production_report"]["poms"]) == 10
    v = client.get(f"/v1/projects/{pid}/revisions/{rid}/validation", headers=h(VIEWER, "viewer")).json()
    assert v["production_candidate"] is True and v["report"]["schema_version"] == "production-candidate-report/0.1"


def test_uploaded_revision_enters_the_approval_workflow(client, make_package):
    pid = project(client)
    rid = uuid.uuid4()
    data = make_package(TENANT_A, pid, rid)
    sha = upload(client, pid, data).json()["artifact_sha256"]
    r = client.post(
        f"/v1/projects/{pid}/revisions/{rid}/transitions",
        json={"to": "submitted", "artifact_sha256": sha},
        headers={**h(MAKER, "pattern_maker"), "Idempotency-Key": uuid.uuid4().hex},
    )
    assert r.json()["status"] == "submitted"


def test_rejections(client, make_package):
    pid = project(client)
    rid = uuid.uuid4()
    data = make_package(TENANT_A, pid, rid)
    assert upload(client, pid, data, sha="omit").json()["code"] == "checksum_required"
    assert upload(client, pid, data, sha="0" * 64).json()["code"] == "checksum_mismatch"
    assert upload(client, pid, data, media="application/zip").status_code == 415
    assert upload(client, pid, data, actor=VIEWER, roles="viewer").json()["code"] == "forbidden_action"
    assert upload(client, pid, data, actor=SME, roles="pattern_sme").json()["code"] == "forbidden_action"
    tampered = bytearray(data)
    tampered[len(data) // 2] ^= 1
    assert upload(client, pid, bytes(tampered)).json()["code"] == "package_invalid"
    assert upload(client, pid, b"PK\x03\x04 not really").json()["code"] == "package_invalid"
    # Package made for another project / tenant.
    other = make_package(TENANT_A, uuid.uuid4(), uuid.uuid4())
    assert upload(client, pid, other).json()["code"] == "package_identity_mismatch"
    foreign = make_package(TENANT_B, pid, uuid.uuid4())
    assert upload(client, pid, foreign).json()["code"] == "package_identity_mismatch"
    # Unknown parent.
    orphan = make_package(TENANT_A, pid, uuid.uuid4(), parent=uuid.uuid4())
    assert upload(client, pid, orphan).json()["code"] == "unknown_parent"
    # Nothing was stored by any rejected attempt; the valid package still uploads.
    assert upload(client, pid, data).status_code == 201


def test_oversize_rejected_before_reading(client):
    pid = project(client)
    big = b"\0" * (4 * 1_048_576 + 1)
    r = upload(client, pid, big)
    assert r.status_code == 413 and r.json()["code"] == "payload_too_large"


def test_tenant_isolation_for_upload_and_download(client, make_package):
    pid_b = project(client, tenant=TENANT_B)
    rid = uuid.uuid4()
    data_b = make_package(TENANT_B, pid_b, rid)
    assert upload(client, pid_b, data_b, tenant=TENANT_B).status_code == 201
    # Tenant A cannot download B's revision or upload into B's project.
    assert client.get(f"/v1/projects/{pid_b}/revisions/{rid}/artifact", headers=h(VIEWER, "viewer")).status_code == 404
    data_a = make_package(TENANT_A, pid_b, uuid.uuid4())
    assert upload(client, pid_b, data_a).status_code == 404


def test_immutable_conflict_on_reused_revision_id(client, make_package):
    pid = project(client)
    rid, p1, p2 = uuid.uuid4(), uuid.uuid4(), uuid.uuid4()
    assert upload(client, pid, make_package(TENANT_A, pid, p1)).status_code == 201
    assert upload(client, pid, make_package(TENANT_A, pid, p2)).status_code == 201
    assert upload(client, pid, make_package(TENANT_A, pid, rid, parent=p1)).status_code == 201
    r = upload(client, pid, make_package(TENANT_A, pid, rid, parent=p2))
    assert r.status_code == 409 and r.json()["code"] == "revision_conflict"


def test_fails_closed_without_storage_or_verifier(database_url):
    app = create_app(Settings(auth_mode=AuthMode.DEV_HEADER, database_url=database_url))
    c = TestClient(app, raise_server_exceptions=False)
    r = c.post(
        f"/v1/projects/{uuid.uuid4()}/revisions",
        content=b"x",
        headers={**h(MAKER, "pattern_maker"), "Content-Type": MEDIA, "X-Content-SHA256": "0" * 64},
    )
    assert r.status_code == 503 and r.json()["code"] in {"storage_unavailable", "verifier_unavailable"}
