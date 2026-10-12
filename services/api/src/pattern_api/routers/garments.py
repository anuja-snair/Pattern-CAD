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

import base64
import binascii
import hashlib
import json
import pathlib
import subprocess
import tempfile
import uuid
from datetime import UTC, datetime
from typing import Annotated, Any, Literal

from fastapi import APIRouter, Depends, Request
from pattern_ai.garment_intake import (
    IMAGE_TYPES,
    MAX_IMAGE_BYTES,
    GarmentDraft,
    ImageInput,
    describe_from_golden,
    intake_garment_request,
    load_catalogue,
)
from pattern_ai.gateway import Gateway
from pydantic import BaseModel, Field

from .. import audit
from ..authz import Action, require
from ..errors import ERROR_RESPONSES, ApiError
from ..tenancy import TenantContext
from .assistant import POLICY, _ai_audit, get_gateway
from .projects import Db, _get_project

router = APIRouter(prefix="/v1", tags=["garments"], responses=ERROR_RESPONSES)
MAX_TEXT_CHARS = 8000


# ---------------------------------------------------------------- catalogue


def _kernel_describe(kernel_cli: str, timeout_s: float) -> Any:
    def describe(path: pathlib.Path) -> dict[str, Any]:
        proc = subprocess.run(  # noqa: S603 - fixed binary, argument list, no shell
            [kernel_cli, "draft-describe", str(path)],
            capture_output=True,
            timeout=timeout_s,
            check=False,
        )
        if proc.returncode != 0:
            raise ValueError(f"kernel could not describe {path.name}")
        doc: dict[str, Any] = json.loads(proc.stdout)
        return doc

    return describe


def get_catalogue(request: Request) -> list[GarmentDraft]:
    cached: list[GarmentDraft] | None = getattr(request.app.state, "garment_catalogue", None)
    if cached is not None:
        return cached
    s = request.app.state.settings
    if not s.drafts_dir:
        raise ApiError(503, "drafts_unavailable", "No garment drafts are configured for this deployment.")
    describe = (
        _kernel_describe(s.kernel_cli, s.kernel_timeout_s)
        if s.kernel_cli and pathlib.Path(s.kernel_cli).is_file()
        else describe_from_golden
    )
    cat = load_catalogue(pathlib.Path(s.drafts_dir), describe)
    request.app.state.garment_catalogue = cat
    return cat


Catalogue = Annotated[list[GarmentDraft], Depends(get_catalogue)]


class FieldOut(BaseModel):
    code: str
    label: str
    help: str
    range_mm: list[float] | None = None


class GarmentDraftOut(BaseModel):
    draft_id: str
    draft_version: int
    garment_family: str
    display_name: str
    description: str
    status: str
    rights_status: str
    source: str
    pieces: list[str]
    measurements: list[FieldOut]
    parameters: list[FieldOut]


class GarmentDraftsOut(BaseModel):
    drafts: list[GarmentDraftOut]


@router.get("/garment-drafts", response_model=GarmentDraftsOut, operation_id="garment_drafts_list")
def list_garment_drafts(
    catalogue: Catalogue,
    ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))],
) -> GarmentDraftsOut:
    return GarmentDraftsOut(drafts=[GarmentDraftOut(**g.public()) for g in catalogue])


# ---------------------------------------------------------------- intake


class ImageIn(BaseModel):
    media_type: Literal["image/jpeg", "image/png", "image/webp"]
    data_base64: str = Field(max_length=(MAX_IMAGE_BYTES * 4) // 3 + 8)


class GarmentIntakeRequest(BaseModel):
    text: str = Field(min_length=1, max_length=MAX_TEXT_CHARS)
    image: ImageIn | None = None


class ValueOut(BaseModel):
    code: str
    label: str
    value_mm: float
    original_value: float
    original_unit: Literal["mm", "cm", "in"]
    evidence: str
    status: Literal["unconfirmed"]


class StyleNoteOut(BaseModel):
    note: str
    source: Literal["text", "image"]


class ImageStatusOut(BaseModel):
    received: bool
    analysed: bool
    note: str | None = None


class GarmentIntakeResponse(BaseModel):
    status: Literal["rejected", "needs_garment", "needs_information", "ready_to_confirm"]
    draft: GarmentDraftOut | None
    measurements: list[ValueOut]
    parameters: list[ValueOut]
    missing_measurements: list[FieldOut]
    missing_parameters: list[FieldOut]
    style_notes: list[StyleNoteOut]
    questions: list[str]
    issues: list[str]
    image: ImageStatusOut
    provider: str | None
    template: str | None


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
    image = None
    if body.image is not None:
        try:
            raw = base64.b64decode(body.image.data_base64, validate=True)
        except (binascii.Error, ValueError) as e:
            raise ApiError(422, "invalid_image", "The image is not valid base64.") from e
        if body.image.media_type not in IMAGE_TYPES or len(raw) > MAX_IMAGE_BYTES:
            raise ApiError(422, "invalid_image", "Images must be JPEG, PNG or WebP up to 5 MB.")
        image = ImageInput(body.image.media_type, body.image.data_base64, len(raw))
    out = intake_garment_request(
        gateway, tenant_id=ctx.tenant_id, policy=POLICY, text=body.text, catalogue=catalogue, image=image
    )
    _ai_audit(db, ctx, "ai.garment_intake", project_id, out.record, out.status)
    rec = out.record
    ok = next((a for a in reversed(rec.attempts) if a.outcome == "ok"), None) if rec else None
    return GarmentIntakeResponse(
        status=out.status,  # type: ignore[arg-type]
        draft=GarmentDraftOut(**out.draft.public()) if out.draft else None,
        measurements=[ValueOut(**m) for m in out.measurements],
        parameters=[ValueOut(**p) for p in out.parameters],
        missing_measurements=[FieldOut(**m) for m in out.missing_measurements],
        missing_parameters=[FieldOut(**p) for p in out.missing_parameters],
        style_notes=[StyleNoteOut.model_validate(n) for n in out.style_notes],
        questions=out.questions,
        issues=out.issues,
        image=ImageStatusOut(**out.image),
        provider=f"{ok.provider}/{ok.model}" if ok else None,
        template=rec.template if rec else None,
    )


# ---------------------------------------------------------------- drafting


class DraftPatternRequest(BaseModel):
    draft_id: str = Field(pattern=r"^[a-z][a-z0-9_]{0,63}$")
    measurements_mm: dict[str, float]
    params_mm: dict[str, float] = Field(default_factory=dict)
    # The person confirms every value before the kernel drafts (no AI value is used unconfirmed).
    confirmed: Literal[True]


class PackageOut(BaseModel):
    sha256: str
    size_bytes: int
    data_base64: str
    media_type: Literal["application/vnd.pattern-cad.pattx+zip"] = "application/vnd.pattern-cad.pattx+zip"


class DraftPatternResponse(BaseModel):
    draft_id: str
    draft_version: int
    status: str
    report: dict[str, Any]
    svg: str
    package: PackageOut


def _check_inputs(g: GarmentDraft, body: DraftPatternRequest) -> None:
    want_m = {m.code for m in g.measurements}
    want_p = {p.code for p in g.parameters}
    if set(body.measurements_mm) != want_m:
        missing = sorted(want_m - set(body.measurements_mm))
        extra = sorted(set(body.measurements_mm) - want_m)
        raise ApiError(
            422,
            "inputs_mismatch",
            f"Measurements must be exactly {sorted(want_m)}; missing {missing}, unexpected {extra}.",
        )
    if set(body.params_mm) != want_p:
        raise ApiError(422, "inputs_mismatch", f"Parameters must be exactly {sorted(want_p)}.")
    for code, v in body.measurements_mm.items():
        if not (0 < v < 100_000):
            raise ApiError(422, "invalid_value", f"Measurement '{code}' must be a positive number of mm.")
    for p in g.parameters:
        v = body.params_mm[p.code]
        if p.range_mm is not None and not (p.range_mm[0] <= v <= p.range_mm[1]):
            raise ApiError(422, "out_of_range", f"Parameter '{p.code}' is outside the draft's range.")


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
    g = next((x for x in catalogue if x.draft_id == body.draft_id), None)
    if g is None:
        raise ApiError(404, "draft_not_found", "No such garment draft is installed.")
    _check_inputs(g, body)
    if not s.kernel_cli or not pathlib.Path(s.kernel_cli).is_file():
        raise ApiError(503, "kernel_unavailable", "The pattern kernel is not configured for this deployment.")
    with tempfile.TemporaryDirectory(prefix="pcad-draft-") as tmp:
        t = pathlib.Path(tmp)
        (t / "inputs.json").write_text(
            json.dumps(
                {
                    "schema_version": "pattern-draft-inputs/0.1",
                    "measurements_mm": body.measurements_mm,
                    "params_mm": body.params_mm,
                }
            ),
            encoding="utf-8",
        )
        created = datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
        try:
            proc = subprocess.run(  # noqa: S603 - fixed binary, argument list, no shell
                [
                    s.kernel_cli,
                    "draft",
                    str(g.draft_path),
                    str(t / "inputs.json"),
                    "--out",
                    str(t / "out.pattx"),
                    "--report",
                    str(t / "report.json"),
                    "--svg",
                    str(t / "preview.svg"),
                    "--created-at",
                    created,
                ],
                capture_output=True,
                timeout=s.kernel_timeout_s,
                check=False,
            )
        except subprocess.TimeoutExpired as e:
            raise ApiError(504, "kernel_timeout", "The pattern kernel did not finish in time.") from e
        if proc.returncode != 0:
            try:
                msg = str(json.loads(proc.stdout).get("error", "drafting failed"))
            except (json.JSONDecodeError, AttributeError):
                msg = "drafting failed"
            raise ApiError(422, "draft_failed", msg[:500])
        pattx = (t / "out.pattx").read_bytes()
        report = json.loads((t / "report.json").read_text(encoding="utf-8"))
        svg = (t / "preview.svg").read_text(encoding="utf-8")
    digest = hashlib.sha256(pattx).hexdigest()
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
                "package_sha256": digest,
                "status": g.status,
            },
            result="success",
        )
    return DraftPatternResponse(
        draft_id=g.draft_id,
        draft_version=g.draft_version,
        status=g.status,
        report=report,
        svg=svg,
        package=PackageOut(sha256=digest, size_bytes=len(pattx), data_base64=base64.b64encode(pattx).decode()),
    )
