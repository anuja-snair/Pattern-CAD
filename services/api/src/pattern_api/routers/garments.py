"""Prompt-to-pattern endpoints (SPIKE-003).

* ``GET /v1/garment-drafts`` — the installed garment drafts (data, not code):
  what each needs (measurements, per-case parameters with ranges), its status
  and source.
* ``POST /v1/projects/{id}/assistant/garment-intake`` — a person's description
  (text, optional image) → chosen draft, **unconfirmed** values quoted from the
  text, and questions. Nothing is stored; images need tenant consent and an
  image-capable provider, and never supply measurements.
* ``POST /v1/projects/{id}/patterns/draft`` — inputs a person has **confirmed**
  → the kernel drafts the pattern (``pattern-kernel draft``): verified ``.pattx``
  (base64), geometry report and SVG preview. Output is production-blocked while
  drafts are internal prototypes.

Body measurements are sensitive: request bodies are never logged; audit events
carry identifiers and digests only.
"""

from __future__ import annotations

import uuid
from typing import Annotated

from fastapi import APIRouter, Depends, Request
from pattern_ai.garment_intake import GarmentDraft
from pattern_ai.gateway import Gateway

from .. import audit
from ..authz import Action, require
from ..drafting import (
    MAX_TEXT_CHARS,
    DraftPatternRequest,
    DraftPatternResponse,
    GarmentDraftsOut,
    GarmentIntakeRequest,
    GarmentIntakeResponse,
    PatternEditRequest,
    PatternEditResponse,
    build_catalogue,
    drafts_out,
    run_draft,
    run_intake,
    run_pattern_edit,
)
from ..errors import ERROR_RESPONSES
from ..tenancy import TenantContext
from .assistant import _ai_audit, get_gateway
from .projects import Db, _get_project

router = APIRouter(prefix="/v1", tags=["garments"], responses=ERROR_RESPONSES)
__all__ = ["MAX_TEXT_CHARS", "get_catalogue", "router"]


def get_catalogue(request: Request) -> list[GarmentDraft]:
    cached: list[GarmentDraft] | None = getattr(request.app.state, "garment_catalogue", None)
    if cached is not None:
        return cached
    s = request.app.state.settings
    cat = build_catalogue(s.drafts_dir, s.kernel_cli, s.kernel_timeout_s)
    request.app.state.garment_catalogue = cat
    return cat


Catalogue = Annotated[list[GarmentDraft], Depends(get_catalogue)]


@router.get("/garment-drafts", response_model=GarmentDraftsOut, operation_id="garment_drafts_list")
def list_garment_drafts(
    catalogue: Catalogue,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))],
) -> GarmentDraftsOut:
    return drafts_out(catalogue)


@router.post(
    "/projects/{project_id}/assistant/garment-intake",
    response_model=GarmentIntakeResponse,
    operation_id="garment_intake",
)
def garment_intake(
    project_id: uuid.UUID,
    body: GarmentIntakeRequest,
    db: Db,
    catalogue: Catalogue,
    ctx: Annotated[TenantContext, Depends(require(Action.BODY_PROFILE_CREATE))],
    gateway: Annotated[Gateway, Depends(get_gateway)],
) -> GarmentIntakeResponse:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        _get_project(conn, project_id)
    resp, rec, status = run_intake(gateway, ctx.tenant_id, body, catalogue)
    _ai_audit(db, ctx, "ai.garment_intake", project_id, rec, status)
    return resp


@router.post("/projects/{project_id}/patterns/draft", response_model=DraftPatternResponse, operation_id="pattern_draft")
def draft_pattern(
    project_id: uuid.UUID,
    body: DraftPatternRequest,
    request: Request,
    db: Db,
    catalogue: Catalogue,
    ctx: Annotated[TenantContext, Depends(require(Action.GENERATION_RUN))],
) -> DraftPatternResponse:
    s = request.app.state.settings
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        _get_project(conn, project_id)
    resp, g = run_draft(s.kernel_cli, s.kernel_timeout_s, catalogue, body)
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        audit.record(
            conn,
            tenant_id=ctx.tenant_id,
            actor_id=ctx.actor_id,
            action="pattern.drafted",
            aggregate_type="project",
            aggregate_id=project_id,
            summary={
                "draft_id": g.draft_id,
                "draft_version": g.draft_version,
                "package_sha256": resp.package.sha256,
                "status": g.status,
            },
            result="success",
        )
    return resp


@router.post(
    "/projects/{project_id}/assistant/pattern-edit",
    response_model=PatternEditResponse,
    operation_id="pattern_edit",
)
def pattern_edit(
    project_id: uuid.UUID,
    body: PatternEditRequest,
    db: Db,
    catalogue: Catalogue,
    ctx: Annotated[TenantContext, Depends(require(Action.GENERATION_RUN))],
    gateway: Annotated[Gateway, Depends(get_gateway)],
) -> PatternEditResponse:
    """Chat instruction → proposed edits for the pattern editor (nothing is applied or stored)."""
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        _get_project(conn, project_id)
    resp, rec, status = run_pattern_edit(gateway, ctx.tenant_id, body, catalogue)
    _ai_audit(db, ctx, "ai.pattern_edit", project_id, rec, status)
    return resp
