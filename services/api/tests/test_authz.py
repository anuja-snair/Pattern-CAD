"""P1-032: role/action matrix — positive and negative checks for every pair."""

from __future__ import annotations

import pathlib

import pytest
from fastapi import APIRouter, Depends
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.authz import MATRIX, SME_ONLY, Action, Role, allowed, matrix_document, require
from pattern_api.settings import AuthMode, Settings

from .conftest import ACTOR, TENANT

ROOT = pathlib.Path(__file__).resolve().parents[3]


@pytest.mark.parametrize("role", list(Role))
@pytest.mark.parametrize("action", list(Action))
def test_every_role_action_pair(role, action):
    assert allowed(frozenset({role.value}), action) == (action in MATRIX[role])


def test_only_pattern_sme_can_approve_or_release():
    for action in SME_ONLY:
        holders = [r for r in Role if allowed(frozenset({r.value}), action)]
        assert holders == [Role.PATTERN_SME]


def test_unknown_and_empty_roles_grant_nothing():
    assert not any(allowed(frozenset(), a) for a in Action)
    assert not any(allowed(frozenset({"superuser", "PATTERN_SME"}), a) for a in Action)


def test_union_of_roles():
    roles = frozenset({"viewer", "production_operator"})
    assert allowed(roles, Action.EXPORT_DXF) and not allowed(roles, Action.REVISION_UPLOAD)


def test_matrix_contract_has_no_drift():
    committed = (ROOT / "contracts/authz/role-action-matrix.json").read_text()
    assert committed == matrix_document()


def test_dependency_enforces_action_over_http():
    app = create_app(Settings(auth_mode=AuthMode.DEV_HEADER))
    router = APIRouter()

    @router.post("/v1/_probe/approve")
    def probe(_ctx=Depends(require(Action.REVISION_APPROVE))) -> dict[str, bool]:  # noqa: B008
        return {"ok": True}

    app.include_router(router)
    c = TestClient(app)
    h = {"X-Tenant-Id": TENANT, "X-Actor-Id": ACTOR}
    assert (
        c.post("/v1/_probe/approve", headers={**h, "X-Roles": "pattern_maker"}).json()["code"]
        == "forbidden_action"
    )
    assert c.post("/v1/_probe/approve", headers={**h, "X-Roles": "pattern_sme"}).status_code == 200
    assert c.post("/v1/_probe/approve", headers=h).status_code == 403
