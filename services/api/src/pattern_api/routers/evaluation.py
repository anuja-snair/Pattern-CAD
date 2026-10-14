"""Evaluation installs only: who the local web UI acts as (SPIKE-004).

A private evaluation install runs on localhost with development identity
headers (no identity provider yet, R-0009). This endpoint tells the bundled
web UI which organisation and evaluation user to use, so it can run the live
workflow instead of the read-only demo. It answers 404 unless the deployment is
``environment=evaluation`` with ``dev_header`` identity and an evaluation
organisation configured — production deployments can never enable it
(``dev_header`` is refused in production by settings).
"""

from __future__ import annotations

import uuid
from typing import Literal

from fastapi import APIRouter, Request
from pydantic import BaseModel

from ..errors import ERROR_RESPONSES, ApiError
from ..settings import AuthMode

router = APIRouter(prefix="/v1/evaluation", tags=["evaluation"], responses=ERROR_RESPONSES)

# Stable, recognisable evaluation user (not a person).
EVALUATION_ACTOR = uuid.uuid5(uuid.NAMESPACE_URL, "https://pattern-cad.local/evaluation-user")
EVALUATION_ROLES = "pattern_maker,measurement_operator"


class EvaluationIdentity(BaseModel):
    tenant_id: uuid.UUID
    display_name: str
    actor_id: uuid.UUID
    roles: str
    notice: str
    # "workstation": the single-user install (Describe → pattern only, no projects shown).
    mode: Literal["evaluation", "workstation"] = "evaluation"


@router.get("/identity", response_model=EvaluationIdentity, operation_id="evaluation_identity")
def evaluation_identity(request: Request) -> EvaluationIdentity:
    s = request.app.state.settings
    if not (s.environment == "evaluation" and s.auth_mode is AuthMode.DEV_HEADER and s.evaluation_tenant_id):
        raise ApiError(404, "not_found", "Not found.")
    return EvaluationIdentity(
        tenant_id=uuid.UUID(s.evaluation_tenant_id),
        display_name="Evaluation (this computer)",
        actor_id=EVALUATION_ACTOR,
        roles=EVALUATION_ROLES,
        notice="Evaluation install: localhost only, development identity — not for customer data.",
    )
