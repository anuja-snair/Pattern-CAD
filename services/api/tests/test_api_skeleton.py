from __future__ import annotations

import re

import pytest
from fastapi import APIRouter
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.settings import AuthMode, Settings
from pydantic import BaseModel

from .conftest import ACTOR, TENANT

ERROR_KEYS = {"code", "message", "trace_id"}


class Body(BaseModel):
    size_mm: float


def assert_error(resp, status: int, code: str) -> dict:
    assert resp.status_code == status, resp.text
    body = resp.json()
    assert ERROR_KEYS <= set(body), body
    assert body["code"] == code
    assert body["trace_id"] == resp.headers["X-Trace-Id"]
    assert set(body) <= ERROR_KEYS | {"field_errors"}
    return body


def test_health(client: TestClient) -> None:
    for path in ("/health", "/v1/health"):
        r = client.get(path)
        assert r.status_code == 200
        assert r.json()["status"] == "ok"
        assert re.fullmatch(r"[0-9a-f]{32}", r.headers["X-Trace-Id"])


def test_safe_request_id_is_propagated(client: TestClient) -> None:
    r = client.get("/health", headers={"X-Request-Id": "abcd-1234-efgh"})
    assert r.headers["X-Trace-Id"] == "abcd-1234-efgh"


def test_unsafe_request_id_is_replaced(client: TestClient) -> None:
    r = client.get("/health", headers={"X-Request-Id": "bad id\nINJECTED"})
    assert r.headers["X-Trace-Id"] != "bad id\nINJECTED"


def test_not_found_uses_error_contract(client: TestClient) -> None:
    assert_error(client.get("/v1/does-not-exist"), 404, "not_found")


def test_method_not_allowed(client: TestClient) -> None:
    assert_error(client.post("/v1/health"), 405, "method_not_allowed")


def test_no_default_tenant(client: TestClient) -> None:
    assert_error(client.get("/v1/context"), 400, "tenant_context_required")
    assert_error(
        client.get("/v1/context", headers={"X-Tenant-Id": TENANT}), 400, "tenant_context_required"
    )


@pytest.mark.parametrize(
    "tenant",
    ["not-a-uuid", "00000000-0000-0000-0000-000000000000", TENANT.upper()],
)
def test_invalid_tenant_rejected(client: TestClient, tenant: str) -> None:
    r = client.get("/v1/context", headers={"X-Tenant-Id": tenant, "X-Actor-Id": ACTOR})
    assert_error(r, 400, "tenant_context_invalid")


def test_tenant_context_resolved(client: TestClient) -> None:
    r = client.get("/v1/context", headers={"X-Tenant-Id": TENANT, "X-Actor-Id": ACTOR})
    assert r.status_code == 200
    assert r.json() == {"tenant_id": TENANT, "actor_id": ACTOR, "roles": []}


def test_auth_none_fails_closed(closed_client: TestClient) -> None:
    r = closed_client.get("/v1/context", headers={"X-Tenant-Id": TENANT, "X-Actor-Id": ACTOR})
    assert_error(r, 401, "authentication_not_configured")


def test_dev_header_forbidden_in_production() -> None:
    with pytest.raises(ValueError):
        create_app(Settings(environment="production", auth_mode=AuthMode.DEV_HEADER))


def test_payload_too_large() -> None:
    c = TestClient(create_app(Settings(auth_mode=AuthMode.DEV_HEADER, max_request_bytes=10)))
    assert_error(c.post("/v1/health", content=b"x" * 100), 413, "payload_too_large")


def test_unhandled_error_hides_details() -> None:
    app = create_app(Settings())
    boom = APIRouter()

    @boom.get("/v1/boom")
    def _boom() -> None:
        raise RuntimeError("secret /var/data/tenant-x path")

    app.include_router(boom)
    r = TestClient(app, raise_server_exceptions=False).get("/v1/boom")
    body = assert_error(r, 500, "internal_error")
    assert "secret" not in r.text and "/var/data" not in r.text
    assert body["message"] == "An internal error occurred."


def test_validation_error_shape() -> None:
    app = create_app(Settings())
    router = APIRouter()

    @router.post("/v1/echo")
    def _echo(body: Body) -> Body:
        return body

    app.include_router(router)
    r = TestClient(app).post("/v1/echo", json={"size_mm": "lots"})
    body = assert_error(r, 422, "validation_failed")
    assert body["field_errors"][0]["field"] == "body.size_mm"
    assert "lots" not in r.text
