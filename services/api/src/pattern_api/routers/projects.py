"""Projects, revisions and the approval workflow (P1-033; M4-040, M4-050).

Workflow: working → submitted → approved → production_ready, with rejected /
superseded side exits. Every transition:
* requires the action permission for its target state (authz matrix);
* is idempotent (``Idempotency-Key``; replays return the stored result);
* is checksum-bound (the caller states the artifact SHA-256 it reviewed);
* enforces separation of duties (the submitter cannot approve, reject or release);
* refuses ``production_ready`` for synthetic revisions (API and database);
* writes an append-only approval record, an audit event and an outbox event
  in the same transaction.
"""

from __future__ import annotations

import base64
import json
import uuid
from datetime import datetime
from typing import Annotated, Literal

import psycopg
from fastapi import APIRouter, Depends, Header, Query, Request, Response
from pydantic import BaseModel, Field

from .. import audit
from ..authz import Action, require
from ..db import Database
from ..errors import ERROR_RESPONSES, ApiError
from ..tenancy import TenantContext
from ..tracing import current_trace_id

router = APIRouter(prefix="/v1/projects", tags=["projects"], responses=ERROR_RESPONSES)
SYNTHETIC = "SYNTHETIC_NOT_FOR_PRODUCTION"


def get_db(request: Request) -> Database:
    db: Database | None = getattr(request.app.state, "db", None)
    if db is None:
        raise ApiError(503, "database_unavailable", "The database is not configured.")
    return db


Db = Annotated[Database, Depends(get_db)]


class ProjectCreate(BaseModel):
    name: str = Field(min_length=1, max_length=200)
    garment_family: str = Field(pattern=r"^[a-z][a-z0-9_.-]{1,63}$")
    synthetic: bool = False


class ProjectPatch(BaseModel):
    name: str = Field(min_length=1, max_length=200)


class Project(BaseModel):
    project_id: uuid.UUID
    name: str
    garment_family: str
    restriction_labels: list[str]
    row_version: int
    created_at: datetime


class ProjectPage(BaseModel):
    items: list[Project]
    next_cursor: str | None


class Revision(BaseModel):
    revision_id: uuid.UUID
    parent_revision_id: uuid.UUID | None
    status: str
    artifact_sha256: str
    restriction_labels: list[str]
    engine_version: str
    created_at: datetime


class TransitionRequest(BaseModel):
    to: Literal["submitted", "approved", "rejected", "production_ready"]
    artifact_sha256: str = Field(pattern=r"^[0-9a-f]{64}$")
    reason: str | None = Field(default=None, max_length=2000)


class TransitionResult(BaseModel):
    revision_id: uuid.UUID
    status: str
    approval_id: uuid.UUID
    replayed: bool


TRANSITION_ACTION = {
    "submitted": Action.REVISION_SUBMIT,
    "approved": Action.REVISION_APPROVE,
    "rejected": Action.REVISION_REJECT,
    "production_ready": Action.REVISION_PRODUCTION_RELEASE,
}


def _project(row: dict[str, object]) -> Project:
    return Project.model_validate(row)


def _encode_cursor(created_at: datetime, project_id: uuid.UUID) -> str:
    raw = json.dumps([created_at.isoformat(), str(project_id)]).encode()
    return base64.urlsafe_b64encode(raw).decode().rstrip("=")


def _decode_cursor(cursor: str) -> tuple[datetime, uuid.UUID]:
    try:
        raw = base64.urlsafe_b64decode(cursor + "=" * (-len(cursor) % 4))
        ts, pid = json.loads(raw)
        return datetime.fromisoformat(ts), uuid.UUID(pid)
    except (ValueError, TypeError):
        raise ApiError(400, "invalid_cursor", "The pagination cursor is invalid.") from None


def _audit_and_outbox(
    conn: psycopg.Connection[dict[str, object]],
    ctx: TenantContext,
    action: str,
    aggregate_type: str,
    aggregate_id: uuid.UUID,
    summary: dict[str, object],
) -> None:
    """Audit (allowlisted, privacy-safe) + outbox event in the caller's transaction."""
    audit.record(
        conn,
        tenant_id=ctx.tenant_id,
        actor_id=ctx.actor_id,
        action=action,
        aggregate_type=aggregate_type,
        aggregate_id=aggregate_id,
        summary=summary,
    )
    conn.execute(
        "INSERT INTO pattern.outbox_events (tenant_id, event_id, schema_id, aggregate_id, revision,"
        " actor_id, trace_id, payload) VALUES (%s,%s,%s,%s,%s,%s,%s,%s)",
        (
            ctx.tenant_id,
            uuid.uuid4(),
            f"pattern.{action}.v1",
            aggregate_id,
            1,
            ctx.actor_id,
            current_trace_id(),
            json.dumps(summary),
        ),
    )


def _refuse(db: Database, ctx: TenantContext, action: str, aggregate_id: uuid.UUID, err: ApiError) -> ApiError:
    """Record a refused decision (own transaction), then return the error to raise."""
    audit.record_outside(
        db,
        tenant_id=ctx.tenant_id,
        actor_id=ctx.actor_id,
        action=action,
        aggregate_type="pattern_revision",
        aggregate_id=aggregate_id,
        result="denied",
        reason=err.code,
    )
    return err


@router.post("", status_code=201, response_model=Project, operation_id="projects_create")
def create_project(
    body: ProjectCreate,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_CREATE))],
) -> Project:
    labels = [SYNTHETIC] if body.synthetic else []
    pid = uuid.uuid4()
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        row = conn.execute(
            "INSERT INTO pattern.projects (tenant_id, project_id, name, garment_family,"
            " restriction_labels, created_by) VALUES (%s,%s,%s,%s,%s,%s)"
            " RETURNING project_id, name, garment_family, restriction_labels, row_version, created_at",
            (ctx.tenant_id, pid, body.name, body.garment_family, labels, ctx.actor_id),
        ).fetchone()
        assert row is not None
        _audit_and_outbox(conn, ctx, "project.created", "project", pid, {"garment_family": body.garment_family})
    return _project(row)


@router.get("", response_model=ProjectPage, operation_id="projects_list")
def list_projects(
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))],
    limit: Annotated[int, Query(ge=1, le=100)] = 25,
    cursor: str | None = None,
) -> ProjectPage:
    after = _decode_cursor(cursor) if cursor else None
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        rows = conn.execute(
            "SELECT project_id, name, garment_family, restriction_labels, row_version, created_at"
            " FROM pattern.projects WHERE (%s::timestamptz IS NULL OR (created_at, project_id) > (%s, %s))"
            " ORDER BY created_at, project_id LIMIT %s",
            (
                after[0] if after else None,
                after[0] if after else None,
                after[1] if after else None,
                limit + 1,
            ),
        ).fetchall()
    items = [_project(r) for r in rows[:limit]]
    nxt = _encode_cursor(items[-1].created_at, items[-1].project_id) if len(rows) > limit else None
    return ProjectPage(items=items, next_cursor=nxt)


def _get_project(conn: psycopg.Connection[dict[str, object]], pid: uuid.UUID) -> Project:
    row = conn.execute(
        "SELECT project_id, name, garment_family, restriction_labels, row_version, created_at"
        " FROM pattern.projects WHERE project_id = %s",
        (pid,),
    ).fetchone()
    if row is None:
        # Same answer for "absent" and "other tenant's".
        raise ApiError(404, "not_found", "Project not found.")
    return _project(row)


@router.get("/{project_id}", response_model=Project, operation_id="projects_get")
def get_project(
    project_id: uuid.UUID,
    response: Response,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))],
) -> Project:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        p = _get_project(conn, project_id)
    response.headers["ETag"] = f'"{p.row_version}"'
    return p


@router.patch("/{project_id}", response_model=Project, operation_id="projects_patch")
def patch_project(
    project_id: uuid.UUID,
    body: ProjectPatch,
    response: Response,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_EDIT_METADATA))],
    if_match: Annotated[str | None, Header()] = None,
) -> Project:
    if if_match is None:
        raise ApiError(428, "precondition_required", "If-Match with the current ETag is required.")
    try:
        expected = int(if_match.strip('"'))
    except ValueError:
        raise ApiError(400, "invalid_etag", "If-Match must be an ETag from GET.") from None
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        row = conn.execute(
            "UPDATE pattern.projects SET name = %s, row_version = row_version + 1, updated_at = now()"
            " WHERE project_id = %s AND row_version = %s"
            " RETURNING project_id, name, garment_family, restriction_labels, row_version, created_at",
            (body.name, project_id, expected),
        ).fetchone()
        if row is None:
            _get_project(conn, project_id)  # 404 if absent
            raise ApiError(412, "precondition_failed", "The project changed; reload and retry.")
        _audit_and_outbox(conn, ctx, "project.renamed", "project", project_id, {})
    p = _project(row)
    response.headers["ETag"] = f'"{p.row_version}"'
    return p


@router.get("/{project_id}/revisions", response_model=list[Revision], operation_id="revisions_list")
def list_revisions(
    project_id: uuid.UUID,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))],
) -> list[Revision]:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        _get_project(conn, project_id)
        rows = conn.execute(
            "SELECT r.revision_id, r.parent_revision_id, r.status, a.sha256 AS artifact_sha256,"
            " r.restriction_labels, r.engine_version, r.created_at FROM pattern.pattern_revisions r"
            " JOIN pattern.artifacts a ON a.tenant_id = r.tenant_id AND a.artifact_id = r.artifact_id"
            " WHERE r.project_id = %s ORDER BY r.created_at, r.revision_id LIMIT 500",
            (project_id,),
        ).fetchall()
    return [Revision.model_validate(r) for r in rows]


class ValidationOut(BaseModel):
    revision_id: uuid.UUID
    production_candidate: bool
    report: dict[str, object] | None


@router.get(
    "/{project_id}/revisions/{revision_id}/validation",
    response_model=ValidationOut,
    operation_id="revisions_validation",
)
def revision_validation(
    project_id: uuid.UUID,
    revision_id: uuid.UUID,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))],
) -> ValidationOut:
    """The stored production-candidate report computed by the kernel at upload (P1-051)."""
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        row = conn.execute(
            "SELECT summary FROM pattern.pattern_revisions WHERE revision_id = %s AND project_id = %s",
            (revision_id, project_id),
        ).fetchone()
    if row is None:
        raise ApiError(404, "not_found", "Revision not found.")
    summary = row["summary"] if isinstance(row["summary"], dict) else {}
    report = summary.get("production_report")
    return ValidationOut(
        revision_id=revision_id,
        production_candidate=summary.get("production_candidate") is True,
        report=report if isinstance(report, dict) else None,
    )


@router.post(
    "/{project_id}/revisions/{revision_id}/transitions",
    response_model=TransitionResult,
    operation_id="revisions_transition",
)
def transition(
    project_id: uuid.UUID,
    revision_id: uuid.UUID,
    body: TransitionRequest,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))],
    idempotency_key: Annotated[str | None, Header()] = None,
) -> TransitionResult:
    if not idempotency_key or not (8 <= len(idempotency_key) <= 128):
        raise ApiError(428, "idempotency_key_required", "Idempotency-Key (8..128 chars) is required.")
    action = TRANSITION_ACTION[body.to]
    from ..authz import allowed

    if not allowed(ctx.roles, action):
        raise _refuse(
            db,
            ctx,
            f"revision.{body.to}",
            revision_id,
            ApiError(403, "forbidden_action", f"Your role does not permit '{action.value}'."),
        )
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        prior = conn.execute(
            "SELECT approval_id, revision_id, decision FROM pattern.approvals WHERE idempotency_key = %s",
            (idempotency_key,),
        ).fetchone()
        if prior is not None:
            if prior["revision_id"] != revision_id or prior["decision"] != body.to:
                raise ApiError(409, "idempotency_conflict", "Idempotency-Key was used for a different request.")
            status = conn.execute(
                "SELECT status FROM pattern.pattern_revisions WHERE revision_id = %s",
                (revision_id,),
            ).fetchone()
            assert status is not None and isinstance(prior["approval_id"], uuid.UUID)
            return TransitionResult(
                revision_id=revision_id,
                status=str(status["status"]),
                approval_id=prior["approval_id"],
                replayed=True,
            )
        rev = conn.execute(
            "SELECT r.status, r.restriction_labels, r.summary, a.sha256 FROM pattern.pattern_revisions r"
            " JOIN pattern.artifacts a ON a.tenant_id = r.tenant_id AND a.artifact_id = r.artifact_id"
            " WHERE r.revision_id = %s AND r.project_id = %s FOR UPDATE OF r",
            (revision_id, project_id),
        ).fetchone()
        if rev is None:
            raise ApiError(404, "not_found", "Revision not found.")
        act = f"revision.{body.to}"
        if rev["sha256"] != body.artifact_sha256:
            raise _refuse(
                db,
                ctx,
                act,
                revision_id,
                ApiError(409, "checksum_mismatch", "The reviewed artifact is not this revision's artifact."),
            )
        labels = rev["restriction_labels"]
        if body.to == "production_ready" and isinstance(labels, list) and SYNTHETIC in labels:
            raise _refuse(
                db,
                ctx,
                act,
                revision_id,
                ApiError(409, "synthetic_restricted", "Synthetic revisions can never be production-ready."),
            )
        summary = rev["summary"] if isinstance(rev["summary"], dict) else {}
        if body.to == "production_ready" and summary.get("production_candidate") is not True:
            # P1-051: release needs a stored kernel production-candidate report with nothing blocking.
            raise _refuse(
                db,
                ctx,
                act,
                revision_id,
                ApiError(
                    409, "validation_required", "The revision has no passing production-candidate validation report."
                ),
            )
        if body.to in ("approved", "rejected", "production_ready"):
            submitter = conn.execute(
                "SELECT approver_id FROM pattern.approvals WHERE revision_id = %s AND decision = 'submitted'"
                " ORDER BY created_at DESC LIMIT 1",
                (revision_id,),
            ).fetchone()
            if submitter is not None and submitter["approver_id"] == ctx.actor_id:
                raise _refuse(
                    db,
                    ctx,
                    act,
                    revision_id,
                    ApiError(403, "separation_of_duties", "The submitter cannot decide on their own submission."),
                )
        try:
            with conn.transaction():
                conn.execute(
                    "UPDATE pattern.pattern_revisions SET status = %s WHERE revision_id = %s",
                    (body.to, revision_id),
                )
        except psycopg.errors.RaiseException:
            raise _refuse(
                db,
                ctx,
                act,
                revision_id,
                ApiError(409, "illegal_transition", f"Cannot move from '{rev['status']}' to '{body.to}'."),
            ) from None
        approval_id = uuid.uuid4()
        conn.execute(
            "INSERT INTO pattern.approvals (tenant_id, approval_id, revision_id, decision, artifact_sha256,"
            " approver_id, reason, idempotency_key) VALUES (%s,%s,%s,%s,%s,%s,%s,%s)",
            (
                ctx.tenant_id,
                approval_id,
                revision_id,
                body.to,
                body.artifact_sha256,
                ctx.actor_id,
                body.reason,
                idempotency_key,
            ),
        )
        _audit_and_outbox(
            conn,
            ctx,
            f"revision.{body.to}",
            "pattern_revision",
            revision_id,
            {"from": rev["status"], "to": body.to},
        )
    return TransitionResult(revision_id=revision_id, status=body.to, approval_id=approval_id, replayed=False)
