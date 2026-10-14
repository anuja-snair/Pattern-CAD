"""P1-052: privacy-safe, complete audit trail (M4-120)."""

from __future__ import annotations

import json
import pathlib
import re
import uuid
from datetime import date

import psycopg
import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.audit import AuditPrivacyError, check_summary
from pattern_api.settings import AuthMode, Settings

ROOT = pathlib.Path(__file__).resolve().parents[3]
TENANT_A, TENANT_B = uuid.uuid4(), uuid.uuid4()
MAKER, SME, OPERATOR, AUDITOR, VIEWER = (uuid.uuid4() for _ in range(5))
TEXT = "Girth A: 84 cm, girth B 100 cm, length A 105 cm. Call me on +44 20 7946 0958."


def h(actor: uuid.UUID, roles: str, tenant: uuid.UUID = TENANT_A) -> dict[str, str]:
    return {"X-Tenant-Id": str(tenant), "X-Actor-Id": str(actor), "X-Roles": roles}


@pytest.fixture(scope="module")
def client(database_url: str) -> TestClient:
    with psycopg.connect(database_url, autocommit=True) as c:
        for t in (TENANT_A, TENANT_B):
            c.execute("INSERT INTO pattern.tenants VALUES (%s, %s, %s)", (t, f"t-{t.hex[:8]}", "Tenant"))
    s = Settings(
        auth_mode=AuthMode.DEV_HEADER,
        database_url=database_url,
        ai_mode="mock",
        registry_dir=str(ROOT / "fixtures" / "mock_trouser"),
        today_override=date(2026, 10, 11),
    )
    return TestClient(create_app(s), raise_server_exceptions=False)


def events(database_url: str, tenant: uuid.UUID = TENANT_A) -> list[dict]:
    with psycopg.connect(database_url) as c:
        cur = c.execute(
            "SELECT action, result, reason, policy_version, summary, trace_id FROM pattern.audit_events"
            " WHERE tenant_id = %s ORDER BY occurred_at",
            (tenant,),
        )
        cols = [d.name for d in cur.description]
        return [dict(zip(cols, r, strict=True)) for r in cur.fetchall()]


def test_summary_allowlist_rejects_values_text_and_unknown_keys():
    assert check_summary({"count": 3, "artifact_sha256": "a" * 64, "data_classes": ["style_text"]})
    for bad in (
        {"measurements": [840.0]},
        {"count": 84.0},
        {"status": "girth a 84 cm"},
        {"data_classes": ["free text here"]},
        {"redactions": {"email": 1.5}},
        {"redactions": {"a b": 1}},
    ):
        with pytest.raises(AuditPrivacyError):
            check_summary(bad)


def test_intake_view_and_denials_are_audited_without_sensitive_content(client, database_url):
    pid = client.post(
        "/v1/projects",
        json={"name": "A", "garment_family": "trouser", "synthetic": True},
        headers=h(MAKER, "pattern_maker"),
    ).json()["project_id"]
    out = client.post(
        f"/v1/projects/{pid}/intake/measurements", json={"text": TEXT}, headers=h(OPERATOR, "measurement_operator")
    )
    assert out.status_code == 200
    draft = out.json()["draft"]
    ms = [{"code": m["code"], "value_mm": m["value_mm"], "origin": "manual"} for m in draft["measurements"]]
    assert (
        client.post(
            f"/v1/projects/{pid}/body-profiles", json={"measurements": ms}, headers=h(OPERATOR, "measurement_operator")
        ).status_code
        == 201
    )
    assert client.get(f"/v1/projects/{pid}/body-profiles/latest", headers=h(SME, "pattern_sme")).status_code == 200
    # A viewer trying to read sensitive data is refused and the refusal is audited.
    assert client.get(f"/v1/projects/{pid}/body-profiles/latest", headers=h(VIEWER, "viewer")).status_code == 403
    ev = events(database_url)
    actions = [(e["action"], e["result"]) for e in ev]
    assert ("ai.measurement_intake", "success") in actions
    assert ("body_profile.confirmed", "success") in actions
    assert ("body_profile.viewed", "success") in actions
    assert ("authz.body_profile.view_sensitive", "denied") in actions
    ai = next(e for e in ev if e["action"] == "ai.measurement_intake")
    assert ai["summary"]["provider"] == "mock" and ai["summary"]["redactions"] == {"phone": 1}
    assert ai["summary"]["data_classes"] == ["body_measurements_text"] and len(ai["summary"]["input_sha256"]) == 64
    # Nothing sensitive anywhere in the trail.
    blob = json.dumps([e["summary"] for e in ev]) + json.dumps([e["reason"] for e in ev])
    # Random ids and digests may contain any digits; they are not content (R-0014).
    blob = re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|[0-9a-f]{64}", "<id>", blob)
    for needle in ("84", "1000", "girth", "7946", "cm"):
        assert needle not in blob, needle
    assert all(e["policy_version"].startswith("authz-matrix/") and e["trace_id"] for e in ev)


def test_refused_transitions_are_audited(client, database_url):
    from .test_workflow import seed_revision  # noqa: PLC0415 - reuse the revision seeder

    pid = client.post(
        "/v1/projects", json={"name": "B", "garment_family": "trouser"}, headers=h(MAKER, "pattern_maker")
    ).json()["project_id"]
    rid, sha = seed_revision(database_url, pid, synthetic=False, tenant=TENANT_A)

    def move(to, actor, roles):  # type: ignore[no-untyped-def]
        return client.post(
            f"/v1/projects/{pid}/revisions/{rid}/transitions",
            json={"to": to, "artifact_sha256": sha},
            headers={**h(actor, roles), "Idempotency-Key": uuid.uuid4().hex},
        )

    assert move("submitted", MAKER, "pattern_maker").status_code == 200
    assert move("approved", MAKER, "pattern_maker,pattern_sme").json()["code"] == "separation_of_duties"
    assert move("approved", MAKER, "pattern_maker").json()["code"] == "forbidden_action"
    with psycopg.connect(database_url) as c:
        rows = c.execute(
            "SELECT action, result, reason FROM pattern.audit_events WHERE aggregate_id = %s ORDER BY occurred_at",
            (rid,),
        ).fetchall()
    assert ("revision.submitted", "success", None) in rows
    assert ("revision.approved", "denied", "separation_of_duties") in rows
    assert ("revision.approved", "denied", "forbidden_action") in rows


def test_audit_endpoint_role_tenant_and_pagination(client, database_url):
    r = client.get("/v1/audit", headers=h(VIEWER, "viewer"))
    assert r.json()["code"] == "forbidden_action"
    seen, cursor = [], None
    while True:
        page = client.get(
            "/v1/audit",
            params={"limit": 3, **({"cursor": cursor} if cursor else {})},
            headers=h(AUDITOR, "tenant_admin"),
        ).json()
        seen += page["items"]
        cursor = page["next_cursor"]
        if not cursor:
            break
    assert len(seen) == len(events(database_url)) and len({e["audit_event_id"] for e in seen}) == len(seen)
    other = client.get("/v1/audit", headers=h(AUDITOR, "tenant_admin", TENANT_B)).json()["items"]
    assert all(e["actor_id"] != str(OPERATOR) for e in other)


def test_audit_table_constraints(database_url):
    with psycopg.connect(database_url, autocommit=True) as c, pytest.raises(psycopg.errors.CheckViolation):
        c.execute(
            "INSERT INTO pattern.audit_events (tenant_id, audit_event_id, actor_id, action, aggregate_type,"
            " aggregate_id, trace_id, result) VALUES (%s,%s,%s,'x','y',%s,'t','maybe')",
            (TENANT_A, uuid.uuid4(), uuid.uuid4(), uuid.uuid4()),
        )
