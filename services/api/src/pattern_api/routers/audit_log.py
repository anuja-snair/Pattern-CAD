"""Read-only audit trail (P1-052; M4-120). Tenant-scoped by RLS; needs `audit.view`."""

from __future__ import annotations

import base64
import json
import uuid
from datetime import datetime
from typing import Annotated, Any, Literal

from fastapi import APIRouter, Depends, Query
from pydantic import BaseModel

from ..authz import Action, require
from ..errors import ERROR_RESPONSES, ApiError
from ..tenancy import TenantContext
from .projects import Db

router = APIRouter(prefix="/v1/audit", tags=["audit"], responses=ERROR_RESPONSES)


class AuditEvent(BaseModel):
    audit_event_id: uuid.UUID
    occurred_at: datetime
    actor_id: uuid.UUID
    action: str
    aggregate_type: str
    aggregate_id: uuid.UUID
    result: Literal["success", "denied", "failed"]
    reason: str | None
    policy_version: str
    trace_id: str
    summary: dict[str, Any]


class AuditPage(BaseModel):
    items: list[AuditEvent]
    next_cursor: str | None


def _cursor(ts: datetime, eid: uuid.UUID) -> str:
    return base64.urlsafe_b64encode(json.dumps([ts.isoformat(), str(eid)]).encode()).decode().rstrip("=")


@router.get("", response_model=AuditPage, operation_id="audit_list")
def list_audit(
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.AUDIT_VIEW))],
    aggregate_id: uuid.UUID | None = None,
    limit: Annotated[int, Query(ge=1, le=200)] = 50,
    cursor: str | None = None,
) -> AuditPage:
    after: tuple[datetime, uuid.UUID] | None = None
    if cursor:
        try:
            ts, eid = json.loads(base64.urlsafe_b64decode(cursor + "=" * (-len(cursor) % 4)))
            after = (datetime.fromisoformat(ts), uuid.UUID(eid))
        except (ValueError, TypeError):
            raise ApiError(400, "invalid_cursor", "The pagination cursor is invalid.") from None
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        rows = conn.execute(
            "SELECT audit_event_id, occurred_at, actor_id, action, aggregate_type, aggregate_id, result, reason,"
            " policy_version, trace_id, summary FROM pattern.audit_events"
            " WHERE (%s::uuid IS NULL OR aggregate_id = %s)"
            " AND (%s::timestamptz IS NULL OR (occurred_at, audit_event_id) > (%s, %s))"
            " ORDER BY occurred_at, audit_event_id LIMIT %s",
            (
                aggregate_id,
                aggregate_id,
                after[0] if after else None,
                after[0] if after else None,
                after[1] if after else None,
                limit + 1,
            ),
        ).fetchall()
    items = [AuditEvent.model_validate(r) for r in rows[:limit]]
    nxt = _cursor(items[-1].occurred_at, items[-1].audit_event_id) if len(rows) > limit else None
    return AuditPage(items=items, next_cursor=nxt)
