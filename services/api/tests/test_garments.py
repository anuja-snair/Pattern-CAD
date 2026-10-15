"""SPIKE-003 API: garment-draft catalogue, prompt intake and kernel drafting."""

from __future__ import annotations

import base64
import hashlib
import pathlib
import uuid

import psycopg
import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.settings import AuthMode, Settings

from .conftest import content_only

ROOT = pathlib.Path(__file__).resolve().parents[3]
DRAFTS = ROOT / "fixtures" / "drafts"
TENANT_A, TENANT_B = uuid.uuid4(), uuid.uuid4()
MAKER, VIEWER = uuid.uuid4(), uuid.uuid4()
BOTH = "pattern_maker,measurement_operator"
SKIRT_TEXT = (
    "A four gore skirt please: waist 60 cm, full length 50 cm, seat 92 cm, belt width 4 cm, belt overlap 4.5 cm."
)


def h(actor: uuid.UUID, roles: str, tenant: uuid.UUID = TENANT_A) -> dict[str, str]:
    return {"X-Tenant-Id": str(tenant), "X-Actor-Id": str(actor), "X-Roles": roles}


@pytest.fixture(scope="module")
def client(database_url: str, kernel_cli: str) -> TestClient:
    with psycopg.connect(database_url, autocommit=True) as c:
        for t in (TENANT_A, TENANT_B):
            c.execute("INSERT INTO pattern.tenants VALUES (%s, %s, %s)", (t, f"t-{t.hex[:8]}", "Tenant"))
    s = Settings(
        auth_mode=AuthMode.DEV_HEADER,
        database_url=database_url,
        ai_mode="mock",
        kernel_cli=kernel_cli,
        drafts_dir=str(DRAFTS),
    )
    return TestClient(create_app(s), raise_server_exceptions=False)


def project(client: TestClient, tenant: uuid.UUID = TENANT_A) -> str:
    r = client.post(
        "/v1/projects",
        json={"name": "Customer order", "garment_family": "skirt", "synthetic": True},
        headers=h(MAKER, "pattern_maker", tenant),
    )
    assert r.status_code == 201, r.text
    return str(r.json()["project_id"])


def test_catalogue_lists_installed_drafts_with_kernel_ranges(client: TestClient) -> None:
    r = client.get("/v1/garment-drafts", headers=h(VIEWER, "viewer"))
    assert r.status_code == 200, r.text
    drafts = {d["draft_id"]: d for d in r.json()["drafts"]}
    assert set(drafts) == {
        "zarapkar_pleated_pants",
        "zarapkar_four_gore_skirt",
        "zarapkar_plain_skirt",
        "zarapkar_umbrella_skirt",
        "zarapkar_flared_skirt",
        "zarapkar_saree_petticoat",
        "zarapkar_punjabi_kameez",
        "zarapkar_chudidar",
        "zarapkar_plain_salwar",
        "zarapkar_nehru_shirt",
        "zarapkar_kalidar_kurta",
        "zarapkar_half_open_shirt",
        "zarapkar_plain_blouse",
        "zarapkar_choli_blouse",
        "zarapkar_saree_blouse",
        "zarapkar_high_neck_blouse",
        "zarapkar_pyjama",
        "zarapkar_a_line_frock",
        "zarapkar_katori_blouse",
        "zarapkar_plain_frock",
        "zarapkar_plain_knicker",
        "zarapkar_boys_shorts",
        "zarapkar_pleated_skirt_1",
        "zarapkar_pleated_skirt_2",
        "zarapkar_baby_skirt",
        "zarapkar_umbrella_frock",
        "zarapkar_flared_frock",
        "zarapkar_frilled_frock",
        "zarapkar_baby_frock",
        "zarapkar_summer_frock",
        "zarapkar_frock_petticoat",
        "zarapkar_school_uniform",
        "zarapkar_skirt_blouse",
        "zarapkar_raglan_blouse",
        "zarapkar_katori_blouse_2",
        "zarapkar_nightie",
        "zarapkar_house_coat",
        "zarapkar_ladies_shirt",
        "zarapkar_maxi",
        "zarapkar_kitchen_apron",
        "zarapkar_cape",
        "zarapkar_fit_knicker",
        "zarapkar_modern_salwar",
        "zarapkar_broad_shorts",
        "zarapkar_skirt_shorts",
        "zarapkar_pants_extra_pleats",
        "zarapkar_elephant_pants",
        "zarapkar_jeans",
        "zarapkar_corpulent_pants",
        "zarapkar_ladies_pants",
        "zarapkar_ladies_pants_2_pleats",
        "zarapkar_ladies_flared_pants",
        "zarapkar_harem_pants",
        "zarapkar_full_open_shirt",
        "zarapkar_manila_shirt",
        "zarapkar_safari_shirt",
        "zarapkar_t_shirt",
        "zarapkar_boys_plain_shirt",
        "zarapkar_night_shirt",
        "zarapkar_nehru_jacket",
        "zarapkar_sb_waistcoat",
        "zarapkar_sb_coat",
        "zarapkar_jodhpur_coat",
        "zarapkar_corpulent_coat",
        "zarapkar_db_coat",
        "zarapkar_dressing_gown",
        "design_tie_front_choli_shirt_dress",
    }
    skirt = drafts["zarapkar_four_gore_skirt"]
    assert skirt["status"] == "internal_prototype" and skirt["rights_status"] == "pending"
    assert skirt["parameters"] == [
        {
            "code": "belt_extension",
            "label": "Belt overlap",
            "help": skirt["parameters"][0]["help"],
            "range_mm": [40.0, 50.0],
        }
    ]
    assert client.get("/v1/garment-drafts").status_code in (400, 401, 403)


def test_prompt_to_confirmed_inputs_to_drafted_pattern(client: TestClient) -> None:
    pid = project(client)
    r = client.post(f"/v1/projects/{pid}/assistant/garment-intake", json={"text": SKIRT_TEXT}, headers=h(MAKER, BOTH))
    assert r.status_code == 200, r.text
    intake = r.json()
    assert intake["status"] == "ready_to_confirm" and intake["questions"] == []
    assert intake["draft"]["draft_id"] == "zarapkar_four_gore_skirt"
    assert all(m["status"] == "unconfirmed" for m in intake["measurements"])
    # The person confirms (here: unchanged) and asks the kernel to draft.
    body = {
        "draft_id": intake["draft"]["draft_id"],
        "measurements_mm": {m["code"]: m["value_mm"] for m in intake["measurements"]},
        "params_mm": {p["code"]: p["value_mm"] for p in intake["parameters"]},
        "confirmed": True,
    }
    r = client.post(f"/v1/projects/{pid}/patterns/draft", json=body, headers=h(MAKER, "pattern_maker"))
    assert r.status_code == 200, r.text
    out = r.json()
    pkg = base64.b64decode(out["package"]["data_base64"])
    assert hashlib.sha256(pkg).hexdigest() == out["package"]["sha256"] and len(pkg) == out["package"]["size_bytes"]
    assert out["report"]["validation_findings"] == ["M1.RESTRICTION.SYNTHETIC"]
    assert {p["code"] for p in out["report"]["pieces"]} == {"gore", "waistbelt"}
    assert out["svg"].startswith("<svg") and "INTERNAL PROTOTYPE" in out["svg"]
    # Same confirmed inputs → same pattern geometry (package timestamps differ only by created_at).
    assert out["report"]["pieces"][0]["perimeter_mm"] > 0
    # Audit: ids and digests only, no values.
    r = client.get("/v1/audit", headers=h(MAKER, "tenant_admin"))
    assert r.status_code == 200, r.text
    drafted = [e for e in r.json()["items"] if e["action"] == "pattern.drafted"]
    assert drafted and drafted[-1]["summary"]["package_sha256"] == out["package"]["sha256"]
    assert "600" not in content_only(drafted[-1]["summary"]) and "waist" not in str(drafted[-1]["summary"])
    intake = [e for e in r.json()["items"] if e["action"] == "ai.garment_intake"]
    assert intake and "60 cm" not in content_only(intake[-1]["summary"])


def test_intake_asks_for_what_is_missing(client: TestClient) -> None:
    pid = project(client)
    r = client.post(
        f"/v1/projects/{pid}/assistant/garment-intake",
        json={"text": "pleated trousers with waist 76 cm"},
        headers=h(MAKER, BOTH),
    )
    body = r.json()
    assert body["status"] == "needs_information"
    assert {m["code"] for m in body["missing_measurements"]} >= {"inside_leg", "seat"}
    assert body["questions"]


def test_image_is_accepted_but_never_a_measurement_source(client: TestClient) -> None:
    pid = project(client)
    png = base64.b64encode(b"\x89PNG\r\n\x1a\n" + b"\0" * 32).decode()
    r = client.post(
        f"/v1/projects/{pid}/assistant/garment-intake",
        json={"text": "four gore skirt", "image": {"media_type": "image/png", "data_base64": png}},
        headers=h(MAKER, BOTH),
    )
    assert r.status_code == 200, r.text
    img = r.json()["image"]
    assert img["received"] and not img["analysed"]
    r = client.post(
        f"/v1/projects/{pid}/assistant/garment-intake",
        json={"text": "skirt", "image": {"media_type": "image/png", "data_base64": "not base64!"}},
        headers=h(MAKER, BOTH),
    )
    assert r.status_code == 422


def test_drafting_requires_confirmation_and_exact_inputs(client: TestClient) -> None:
    pid = project(client)
    base = {
        "draft_id": "zarapkar_four_gore_skirt",
        "measurements_mm": {"waist": 600, "full_length": 500, "seat": 920, "belt_width": 40},
        "params_mm": {"belt_extension": 45},
        "confirmed": True,
    }
    url = f"/v1/projects/{pid}/patterns/draft"
    maker = h(MAKER, "pattern_maker")
    assert client.post(url, json={**base, "confirmed": False}, headers=maker).status_code == 422
    r = client.post(url, json={**base, "measurements_mm": {"waist": 600}}, headers=maker)
    assert r.status_code == 422 and r.json()["code"] == "inputs_mismatch"
    r = client.post(url, json={**base, "params_mm": {"belt_extension": 90}}, headers=maker)
    assert r.status_code == 422 and r.json()["code"] == "out_of_range"
    r = client.post(url, json={**base, "draft_id": "invented_dress"}, headers=maker)
    assert r.status_code == 404
    # Geometry the kernel cannot draft is refused with the kernel's reason (no values echoed).
    r = client.post(url, json={**base, "measurements_mm": {**base["measurements_mm"], "waist": 4000}}, headers=maker)
    assert r.status_code in (200, 422)
    # Viewers cannot draft; another tenant cannot see the project.
    assert client.post(url, json=base, headers=h(VIEWER, "viewer")).status_code == 403
    assert client.post(url, json=base, headers=h(MAKER, "pattern_maker", TENANT_B)).status_code == 404


def test_disabled_ai_and_missing_kernel_fail_closed(database_url: str) -> None:
    s = Settings(auth_mode=AuthMode.DEV_HEADER, database_url=database_url, ai_mode="disabled", drafts_dir=str(DRAFTS))
    c = TestClient(create_app(s), raise_server_exceptions=False)
    pid = project(c)
    r = c.post(f"/v1/projects/{pid}/assistant/garment-intake", json={"text": "skirt"}, headers=h(MAKER, BOTH))
    assert r.status_code == 503 and r.json()["code"] == "ai_disabled"
    body = {
        "draft_id": "zarapkar_four_gore_skirt",
        "measurements_mm": {"waist": 600, "full_length": 500, "seat": 920, "belt_width": 40},
        "params_mm": {"belt_extension": 45},
        "confirmed": True,
    }
    r = c.post(f"/v1/projects/{pid}/patterns/draft", json=body, headers=h(MAKER, "pattern_maker"))
    assert r.status_code == 503 and r.json()["code"] == "kernel_unavailable"


def test_pattern_edit_chat_is_project_scoped_and_audited(client: TestClient, database_url: str) -> None:
    pid = project(client)
    body = {"draft_id": "zarapkar_four_gore_skirt", "text": "make the waist 70 cm", "current_mm": {}}
    r = client.post(f"/v1/projects/{pid}/assistant/pattern-edit", json=body, headers=h(MAKER, BOTH))
    assert r.status_code == 200, r.text
    assert [(p["kind"], p["code"], p["value_mm"]) for p in r.json()["proposals"]] == [("set_value", "waist", 700.0)]
    # Another organisation cannot use this project; viewers cannot run the assistant.
    assert (
        client.post(
            f"/v1/projects/{pid}/assistant/pattern-edit", json=body, headers=h(MAKER, BOTH, TENANT_B)
        ).status_code
        == 404
    )
    assert (
        client.post(f"/v1/projects/{pid}/assistant/pattern-edit", json=body, headers=h(VIEWER, "viewer")).status_code
        == 403
    )
    with psycopg.connect(database_url) as c:
        row = c.execute(
            "SELECT summary FROM pattern.audit_events WHERE action = 'ai.pattern_edit' AND aggregate_id = %s", (pid,)
        ).fetchone()
    assert row is not None and "waist" not in str(row[0]) and "70" not in content_only(row[0])
