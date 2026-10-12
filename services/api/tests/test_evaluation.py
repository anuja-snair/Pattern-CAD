"""SPIKE-004: the evaluation identity endpoint exists only on evaluation installs."""

from __future__ import annotations

import uuid

import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.routers.evaluation import EVALUATION_ACTOR, EVALUATION_ROLES
from pattern_api.settings import AuthMode, Settings

TENANT = str(uuid.uuid4())


def test_evaluation_install_publishes_its_identity() -> None:
    s = Settings(auth_mode=AuthMode.DEV_HEADER, environment="evaluation", evaluation_tenant_id=TENANT)
    r = TestClient(create_app(s)).get("/v1/evaluation/identity")
    assert r.status_code == 200, r.text
    body = r.json()
    assert body["tenant_id"] == TENANT
    assert body["actor_id"] == str(EVALUATION_ACTOR)
    assert body["roles"] == EVALUATION_ROLES
    # Never a privileged role: no approval, release or administration.
    assert set(body["roles"].split(",")) == {"pattern_maker", "measurement_operator"}
    assert "not for customer data" in body["notice"]


@pytest.mark.parametrize(
    "settings",
    [
        Settings(auth_mode=AuthMode.DEV_HEADER),  # development, no evaluation tenant
        Settings(auth_mode=AuthMode.DEV_HEADER, environment="evaluation"),  # tenant not configured
        Settings(),  # closed default
    ],
)
def test_identity_is_absent_elsewhere(settings: Settings) -> None:
    r = TestClient(create_app(settings), raise_server_exceptions=False).get("/v1/evaluation/identity")
    assert r.status_code == 404


@pytest.mark.parametrize(
    "kwargs",
    [
        {"auth_mode": AuthMode.DEV_HEADER, "environment": "development"},
        {"auth_mode": AuthMode.OIDC, "environment": "evaluation"},
        {"auth_mode": AuthMode.DEV_HEADER, "environment": "production"},
    ],
)
def test_evaluation_tenant_is_refused_outside_evaluation_installs(kwargs: dict[str, object]) -> None:
    s = Settings(evaluation_tenant_id=TENANT, **kwargs)  # type: ignore[arg-type]
    with pytest.raises(ValueError):
        s.check()


def test_evaluation_tenant_must_be_a_uuid() -> None:
    s = Settings(auth_mode=AuthMode.DEV_HEADER, environment="evaluation", evaluation_tenant_id="atelier")
    with pytest.raises(ValueError):
        s.check()
