"""Desktop revision sync and branch visibility (P1-035; M4-070).

The sync unit is an immutable project revision:

1. ``GET  /v1/sync/projects/{id}/state?cursor=`` — the desktop's cursor: every
   revision published since the cursor, plus the current heads;
2. ``POST /v1/sync/projects/{id}/push`` — upload a revision package (as P1-034)
   stating the parent the desktop built on (``X-Expected-Parent``); the server
   verifies checksum, package validation and that the package's parent is the
   stated parent, then publishes it in one transaction;
3. if that parent already had another child, the new revision starts a
   *visible branch*: the response and ``state`` report more than one head;
4. the server never merges geometry. The user merges on the desktop with domain
   commands and pushes the result, naming the heads it resolves
   (``X-Resolves-Heads``); those heads stop being heads.

Heads are revisions with no children that are not rejected, superseded or
resolved by another revision. Revoking membership stops future sync at once
(authorisation runs per request); what stays on the desktop is local policy.
"""

from __future__ import annotations

import base64
import json
import uuid
from datetime import datetime
from typing import Annotated

import psycopg
from fastapi import APIRouter, Depends, Header, Query, Request, Response
from pydantic import BaseModel
from starlette.concurrency import run_in_threadpool

from ..authz import Action, require
from ..errors import ERROR_RESPONSES, ApiError
from ..kernel import KernelVerifier
from ..storage import ObjectStore
from ..tenancy import TenantContext
from .artifacts import (
    PATTX_MEDIA_TYPE,
    UploadResult,
    _verify_or_raise,
    checked_sha,
    get_store,
    get_verifier,
    read_body_capped,
    store_revision,
)
from .projects import Db, Revision, _get_project

router = APIRouter(prefix="/v1/sync/projects", tags=["sync"], responses=ERROR_RESPONSES)

MAX_RESOLVES = 16


class SyncRevision(Revision):
    sequence_cursor: str


class SyncState(BaseModel):
    project_id: uuid.UUID
    revisions: list[SyncRevision]
    heads: list[uuid.UUID]
    diverged: bool
    next_cursor: str | None
    cursor: str | None


class PushResult(UploadResult):
    heads: list[uuid.UUID]
    diverged: bool


def _cursor(created_at: datetime, revision_id: uuid.UUID) -> str:
    raw = json.dumps([created_at.isoformat(), str(revision_id)]).encode()
    return base64.urlsafe_b64encode(raw).decode().rstrip("=")


def _uncursor(cursor: str) -> tuple[datetime, uuid.UUID]:
    try:
        raw = base64.urlsafe_b64decode(cursor + "=" * (-len(cursor) % 4))
        ts, rid = json.loads(raw)
        return datetime.fromisoformat(ts), uuid.UUID(rid)
    except (ValueError, TypeError):
        raise ApiError(400, "invalid_cursor", "The sync cursor is invalid.") from None


def heads(conn: psycopg.Connection[dict[str, object]], project_id: uuid.UUID) -> list[uuid.UUID]:
    rows = conn.execute(
        "SELECT r.revision_id FROM pattern.pattern_revisions r"
        " WHERE r.project_id = %s AND r.status NOT IN ('rejected', 'superseded')"
        " AND NOT EXISTS (SELECT 1 FROM pattern.pattern_revisions c"
        "   WHERE c.parent_revision_id = r.revision_id AND c.status NOT IN ('rejected'))"
        " AND NOT EXISTS (SELECT 1 FROM pattern.pattern_revisions m"
        "   WHERE m.project_id = r.project_id AND m.summary->'resolves' ? r.revision_id::text)"
        " ORDER BY r.created_at, r.revision_id",
        (project_id,),
    ).fetchall()
    return [r["revision_id"] for r in rows if isinstance(r["revision_id"], uuid.UUID)]


@router.get("/{project_id}/state", response_model=SyncState, operation_id="sync_state")
def sync_state(
    project_id: uuid.UUID,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.SYNC_REVISIONS))],
    cursor: str | None = None,
    limit: Annotated[int, Query(ge=1, le=500)] = 200,
) -> SyncState:
    after = _uncursor(cursor) if cursor else None
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        _get_project(conn, project_id)
        rows = conn.execute(
            "SELECT r.revision_id, r.parent_revision_id, r.status, a.sha256 AS artifact_sha256,"
            " r.restriction_labels, r.engine_version, r.created_at FROM pattern.pattern_revisions r"
            " JOIN pattern.artifacts a ON a.tenant_id = r.tenant_id AND a.artifact_id = r.artifact_id"
            " WHERE r.project_id = %s AND (%s::timestamptz IS NULL OR (r.created_at, r.revision_id) > (%s, %s))"
            " ORDER BY r.created_at, r.revision_id LIMIT %s",
            (
                project_id,
                after[0] if after else None,
                after[0] if after else None,
                after[1] if after else None,
                limit + 1,
            ),
        ).fetchall()
        hs = heads(conn, project_id)
    page = rows[:limit]
    revs = [
        SyncRevision.model_validate(
            {**r, "sequence_cursor": _cursor(r["created_at"], r["revision_id"])}  # type: ignore[arg-type]
        )
        for r in page
    ]
    last = revs[-1].sequence_cursor if revs else cursor
    return SyncState(
        project_id=project_id,
        revisions=revs,
        heads=hs,
        diverged=len(hs) > 1,
        next_cursor=last if len(rows) > limit else None,
        cursor=last,
    )


def _parse_parent(value: str | None) -> uuid.UUID | None:
    if value is None:
        raise ApiError(
            428, "expected_parent_required", "X-Expected-Parent (a revision ID or 'none') is required for sync."
        )
    if value.strip().lower() == "none":
        return None
    try:
        return uuid.UUID(value)
    except ValueError:
        raise ApiError(400, "invalid_expected_parent", "X-Expected-Parent must be a revision ID or 'none'.") from None


def _parse_resolves(value: str | None) -> tuple[uuid.UUID, ...]:
    if not value:
        return ()
    parts = [p.strip() for p in value.split(",") if p.strip()]
    if len(parts) > MAX_RESOLVES:
        raise ApiError(400, "too_many_resolves", f"At most {MAX_RESOLVES} heads can be resolved at once.")
    try:
        return tuple(sorted({uuid.UUID(p) for p in parts}))
    except ValueError:
        raise ApiError(400, "invalid_resolves", "X-Resolves-Heads must be comma-separated revision IDs.") from None


def _with_heads(db: Db, ctx: TenantContext, project_id: uuid.UUID, out: UploadResult) -> PushResult:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        hs = heads(conn, project_id)
    return PushResult.model_validate({**out.model_dump(), "heads": hs, "diverged": len(hs) > 1})


@router.post(
    "/{project_id}/push",
    status_code=201,
    response_model=PushResult,
    operation_id="sync_push",
    openapi_extra={
        "requestBody": {
            "required": True,
            "content": {PATTX_MEDIA_TYPE: {"schema": {"type": "string", "format": "binary"}}},
        }
    },
)
async def sync_push(
    project_id: uuid.UUID,
    request: Request,
    response: Response,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.SYNC_REVISIONS))],
    store: Annotated[ObjectStore, Depends(get_store)],
    verifier: Annotated[KernelVerifier, Depends(get_verifier)],
    content_type: Annotated[str | None, Header()] = None,
    x_content_sha256: Annotated[str | None, Header()] = None,
    x_expected_parent: Annotated[str | None, Header()] = None,
    x_resolves_heads: Annotated[str | None, Header()] = None,
) -> PushResult:
    if (content_type or "").split(";")[0].strip() != PATTX_MEDIA_TYPE:
        raise ApiError(415, "unsupported_media_type", f"Push a .pattx package as {PATTX_MEDIA_TYPE}.")
    parent = _parse_parent(x_expected_parent)
    resolves = _parse_resolves(x_resolves_heads)
    data = await read_body_capped(request, request.app.state.settings.max_artifact_bytes)
    sha = checked_sha(data, x_content_sha256)
    result = await run_in_threadpool(_verify_or_raise, verifier, data)
    out = await run_in_threadpool(
        lambda: store_revision(
            db,
            store,
            ctx,
            project_id,
            data,
            sha,
            result,
            expected_parent=parent,
            check_expected_parent=True,
            audit_action="revision.synced",
            resolves=resolves,
        )
    )
    if out.replayed:
        response.status_code = 200
    return await run_in_threadpool(_with_heads, db, ctx, project_id, out)
