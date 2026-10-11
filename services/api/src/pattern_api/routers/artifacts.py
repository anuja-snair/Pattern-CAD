"""Revision upload and download over content-addressed storage (P1-034; M4-060, M4-070).

Upload ``POST /v1/projects/{project_id}/revisions`` (raw ``.pattx`` body):

1. the client states the SHA-256 it is sending (``X-Content-SHA256``); the
   server recomputes it — a mismatch is refused before anything is stored;
2. the kernel verifier opens the package with the hostile-input reader;
3. the package's tenant and project must be the request's tenant and project,
   and its parent (if any) must be a revision of the same project;
4. the revision identity is the package's ``revision_id``: re-uploading the
   same revision with the same bytes is an idempotent replay; the same
   revision ID with different bytes is a conflict (revisions are immutable);
5. bytes go to the tenant-prefixed object store, then artifact + revision +
   audit + outbox rows are written in one transaction. Restriction labels are
   the union of the project's and the package's, so synthetic stays synthetic.

Download returns the verified bytes only to callers who may view the project.
"""

from __future__ import annotations

import hashlib
import uuid
from typing import Annotated, Any

import psycopg
from fastapi import APIRouter, Depends, Header, Request, Response
from psycopg.types.json import Jsonb
from pydantic import BaseModel
from starlette.concurrency import run_in_threadpool

from .. import audit
from ..authz import Action, require
from ..errors import ERROR_RESPONSES, ApiError
from ..kernel import KernelUnavailableError, KernelVerifier, VerifyResult
from ..storage import CorruptObjectError, ObjectStore
from ..tenancy import TenantContext
from .projects import SYNTHETIC, Db, Revision, _audit_and_outbox, _get_project

router = APIRouter(prefix="/v1/projects", tags=["revisions"], responses=ERROR_RESPONSES)
PATTX_MEDIA_TYPE = "application/vnd.pattern-cad.pattx"


class UploadResult(Revision):
    project_id: uuid.UUID
    replayed: bool
    achieved_level: str
    branch_point: bool = False


class ArtifactLimits(BaseModel):
    max_bytes: int


def get_store(request: Request) -> ObjectStore:
    store: ObjectStore | None = getattr(request.app.state, "object_store", None)
    if store is None:
        raise ApiError(503, "storage_unavailable", "Artifact storage is not configured.")
    return store


def get_verifier(request: Request) -> KernelVerifier:
    v: KernelVerifier | None = getattr(request.app.state, "kernel_verifier", None)
    if v is None:
        raise ApiError(503, "verifier_unavailable", "Package verification is not configured.")
    return v


async def read_body_capped(request: Request, cap: int) -> bytes:
    """Read a (possibly chunked) body without ever holding more than ``cap`` bytes."""
    buf = bytearray()
    async for chunk in request.stream():
        buf += chunk
        if len(buf) > cap:
            raise ApiError(413, "payload_too_large", "The package exceeds the allowed size.")
    return bytes(buf)


def _verify_or_raise(verifier: KernelVerifier, data: bytes) -> VerifyResult:
    try:
        result = verifier.verify(data)
    except KernelUnavailableError:
        raise ApiError(503, "verifier_unavailable", "Package verification is unavailable; retry later.") from None
    if not result.ok or result.package is None:
        raise ApiError(422, "package_invalid", f"The package failed verification: {result.error}")
    return result


def store_revision(
    db: Any,
    store: ObjectStore,
    ctx: TenantContext,
    project_id: uuid.UUID,
    data: bytes,
    sha: str,
    result: VerifyResult,
    *,
    expected_parent: uuid.UUID | None = None,
    check_expected_parent: bool = False,
    audit_action: str = "revision.uploaded",
    resolves: tuple[uuid.UUID, ...] = (),
) -> UploadResult:
    """Shared by upload (P1-034) and desktop sync (P1-035)."""
    pkg = result.package or {}
    if pkg.get("tenant_id") != str(ctx.tenant_id) or pkg.get("project_id") != str(project_id):
        raise ApiError(
            422,
            "package_identity_mismatch",
            "The package belongs to a different tenant or project than this request.",
        )
    revision_id = uuid.UUID(pkg["revision_id"])
    parent = uuid.UUID(pkg["parent_revision_id"]) if pkg.get("parent_revision_id") else None
    if check_expected_parent and parent != expected_parent:
        raise ApiError(409, "parent_mismatch", "The package's parent is not the expected parent revision.")
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        project = _get_project(conn, project_id)
        existing = conn.execute(
            "SELECT r.revision_id, r.project_id, r.parent_revision_id, r.status, a.sha256 AS artifact_sha256,"
            " r.restriction_labels, r.engine_version, r.created_at, r.summary"
            " FROM pattern.pattern_revisions r JOIN pattern.artifacts a"
            " ON a.tenant_id = r.tenant_id AND a.artifact_id = r.artifact_id WHERE r.revision_id = %s",
            (revision_id,),
        ).fetchone()
        if existing is not None:
            if existing["artifact_sha256"] != sha or existing["project_id"] != project_id:
                raise ApiError(
                    409,
                    "revision_conflict",
                    "This revision ID already exists with different content; revisions are immutable.",
                )
            summary = existing["summary"] if isinstance(existing["summary"], dict) else {}
            return UploadResult.model_validate(
                {
                    **existing,
                    "replayed": True,
                    "achieved_level": summary.get("achieved_level", "unknown"),
                    "branch_point": False,
                }
            )
        branch_point = False
        if parent is not None:
            prow = conn.execute(
                "SELECT project_id FROM pattern.pattern_revisions WHERE revision_id = %s",
                (parent,),
            ).fetchone()
            if prow is None or prow["project_id"] != project_id:
                raise ApiError(409, "unknown_parent", "The parent revision does not exist in this project.")
            branch_point = (
                conn.execute(
                    "SELECT 1 FROM pattern.pattern_revisions WHERE parent_revision_id = %s LIMIT 1",
                    (parent,),
                ).fetchone()
                is not None
            )
        for other in resolves:
            orow = conn.execute(
                "SELECT project_id FROM pattern.pattern_revisions WHERE revision_id = %s",
                (other,),
            ).fetchone()
            if orow is None or orow["project_id"] != project_id or other in (parent, revision_id):
                raise ApiError(409, "invalid_resolution", "A resolved head must be another revision of this project.")
        art = conn.execute("SELECT artifact_id FROM pattern.artifacts WHERE sha256 = %s", (sha,)).fetchone()
        if art is None:
            _, key = store.put(ctx.tenant_id, data)  # idempotent; orphan objects are GC-able
            artifact_id = uuid.uuid4()
            conn.execute(
                "INSERT INTO pattern.artifacts (tenant_id, artifact_id, sha256, media_type, size_bytes,"
                " object_key, created_by) VALUES (%s,%s,%s,%s,%s,%s,%s)",
                (ctx.tenant_id, artifact_id, sha, PATTX_MEDIA_TYPE, len(data), key, ctx.actor_id),
            )
        else:
            artifact_id = art["artifact_id"]
        labels = sorted(set(project.restriction_labels) | set(pkg.get("restriction_labels", [])))
        summary = {
            "package_validation": "kernel",
            "kernel_engine_version": result.engine_version,
            "achieved_level": pkg.get("achieved_level"),
            "error_findings": pkg.get("error_findings"),
            "warning_findings": pkg.get("warning_findings"),
            "generator": pkg.get("generator"),
            # P1-051: the kernel's production-candidate report travels with the revision.
            "production_candidate": bool((pkg.get("production") or {}).get("candidate", False)),
            "production_report": pkg.get("production"),
        }
        if resolves:
            # The desktop merged these heads through domain commands; the server only records it.
            summary["resolves"] = sorted(str(r) for r in resolves)
        try:
            row = conn.execute(
                "INSERT INTO pattern.pattern_revisions (tenant_id, revision_id, project_id, parent_revision_id,"
                " artifact_id, restriction_labels, engine_version, tolerance_profile, summary, created_by)"
                " VALUES (%s,%s,%s,%s,%s,%s,%s,%s,%s,%s)"
                " RETURNING revision_id, project_id, parent_revision_id, status, restriction_labels,"
                " engine_version, created_at",
                (
                    ctx.tenant_id,
                    revision_id,
                    project_id,
                    parent,
                    artifact_id,
                    labels,
                    result.engine_version,
                    pkg.get("tolerance_profile", ""),
                    Jsonb(summary),
                    ctx.actor_id,
                ),
            ).fetchone()
        except psycopg.errors.UniqueViolation:
            # Concurrent upload of the same revision: the client retries and gets a replay.
            raise ApiError(409, "concurrent_upload", "The revision is being uploaded concurrently; retry.") from None
        assert row is not None
        _audit_and_outbox(
            conn,
            ctx,
            audit_action,
            "pattern_revision",
            revision_id,
            {"artifact_sha256": sha, "parent_revision_id": str(parent) if parent else None, "branch": branch_point},
        )
    return UploadResult.model_validate(
        {
            **row,
            "artifact_sha256": sha,
            "replayed": False,
            "achieved_level": str(pkg.get("achieved_level")),
            "branch_point": branch_point,
        }
    )


def checked_sha(data: bytes, declared: str | None) -> str:
    if declared is None:
        raise ApiError(428, "checksum_required", "X-Content-SHA256 with the package checksum is required.")
    sha = hashlib.sha256(data).hexdigest()
    if declared.lower() != sha:
        raise ApiError(400, "checksum_mismatch", "The received bytes do not match X-Content-SHA256.")
    return sha


@router.post(
    "/{project_id}/revisions",
    status_code=201,
    response_model=UploadResult,
    operation_id="revisions_upload",
    openapi_extra={
        "requestBody": {
            "required": True,
            "content": {PATTX_MEDIA_TYPE: {"schema": {"type": "string", "format": "binary"}}},
        }
    },
)
async def upload_revision(
    project_id: uuid.UUID,
    request: Request,
    response: Response,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.REVISION_UPLOAD))],
    store: Annotated[ObjectStore, Depends(get_store)],
    verifier: Annotated[KernelVerifier, Depends(get_verifier)],
    content_type: Annotated[str | None, Header()] = None,
    x_content_sha256: Annotated[str | None, Header()] = None,
) -> UploadResult:
    if (content_type or "").split(";")[0].strip() != PATTX_MEDIA_TYPE:
        raise ApiError(415, "unsupported_media_type", f"Upload a .pattx package as {PATTX_MEDIA_TYPE}.")
    data = await read_body_capped(request, request.app.state.settings.max_artifact_bytes)
    sha = checked_sha(data, x_content_sha256)
    result = await run_in_threadpool(_verify_or_raise, verifier, data)
    out = await run_in_threadpool(store_revision, db, store, ctx, project_id, data, sha, result)
    if out.replayed:
        response.status_code = 200
    if SYNTHETIC in out.restriction_labels:
        response.headers["X-Restriction-Labels"] = SYNTHETIC
    return out


@router.get(
    "/{project_id}/revisions/{revision_id}/artifact",
    operation_id="revisions_download",
    response_class=Response,
    responses={200: {"content": {PATTX_MEDIA_TYPE: {"schema": {"type": "string", "format": "binary"}}}}},
)
def download_revision(
    project_id: uuid.UUID,
    revision_id: uuid.UUID,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))],
    store: Annotated[ObjectStore, Depends(get_store)],
) -> Response:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        row = conn.execute(
            "SELECT a.sha256, r.restriction_labels FROM pattern.pattern_revisions r JOIN pattern.artifacts a"
            " ON a.tenant_id = r.tenant_id AND a.artifact_id = r.artifact_id"
            " WHERE r.revision_id = %s AND r.project_id = %s",
            (revision_id, project_id),
        ).fetchone()
        if row is not None:
            audit.record(
                conn,
                tenant_id=ctx.tenant_id,
                actor_id=ctx.actor_id,
                action="revision.downloaded",
                aggregate_type="pattern_revision",
                aggregate_id=revision_id,
                summary={"artifact_sha256": str(row["sha256"])},
            )
    if row is None:
        raise ApiError(404, "not_found", "Revision not found.")
    sha = str(row["sha256"])
    try:
        data = store.get(ctx.tenant_id, sha)
    except FileNotFoundError:
        raise ApiError(500, "artifact_missing", "The revision's artifact is missing from storage.") from None
    except CorruptObjectError:
        raise ApiError(500, "artifact_corrupt", "The stored artifact failed its integrity check.") from None
    headers = {
        "ETag": f'"{sha}"',
        "X-Content-SHA256": sha,
        "Cache-Control": "private, no-store",
        "Content-Disposition": f'attachment; filename="{revision_id}.pattx"',
        "X-Content-Type-Options": "nosniff",
    }
    labels = row["restriction_labels"]
    if isinstance(labels, list) and SYNTHETIC in labels:
        headers["X-Restriction-Labels"] = SYNTHETIC
    return Response(content=data, media_type=PATTX_MEDIA_TYPE, headers=headers)
