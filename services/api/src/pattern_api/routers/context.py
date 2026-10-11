from __future__ import annotations

import uuid

from fastapi import APIRouter
from pydantic import BaseModel

from ..errors import ERROR_RESPONSES
from ..tenancy import Tenant

router = APIRouter(prefix="/v1", tags=["context"], responses=ERROR_RESPONSES)


class ContextEcho(BaseModel):
    tenant_id: uuid.UUID
    actor_id: uuid.UUID
    roles: list[str]


@router.get("/context", response_model=ContextEcho, operation_id="context_get")
def get_context(ctx: Tenant) -> ContextEcho:
    """Return the resolved tenant/actor context (diagnostic; proves no default tenant)."""
    return ContextEcho(tenant_id=ctx.tenant_id, actor_id=ctx.actor_id, roles=sorted(ctx.roles))
