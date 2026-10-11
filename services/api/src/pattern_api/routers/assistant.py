"""Operator workflow endpoints: intake, confirmation and plan review (P1-044..P1-046).

* ``POST …/intake/measurements`` and ``…/intake/style`` run the M3 assistant
  (P1-037) and return **unconfirmed** drafts with issues and questions. Nothing
  is stored. When tenant AI is disabled they answer ``ai_disabled`` and the
  operator enters values manually (M4-090: deterministic workflows remain).
* ``POST …/body-profiles`` and ``…/style-specs`` store what a person confirmed:
  the server sets ``status = confirmed`` and ``confirmed_by`` = the caller,
  checks every code against the registry and requires every required value.
* ``POST …/plans`` retrieves authorised assets (tenant/rights/approval filters
  before ranking, P1-038), asks the planner (P1-039) and has Module 2 check the
  plan independently through the kernel CLI. It returns evidence for review;
  it does not execute generation.

Body measurements are sensitive: request bodies are never logged and audit
events carry identifiers only.
"""

from __future__ import annotations

import json
import os
import pathlib
import subprocess
import tempfile
import uuid
from datetime import UTC, date, datetime
from typing import Annotated, Any, Literal

from fastapi import APIRouter, Depends, Request
from pattern_ai.extraction import IntakeOutcome, extract_measurements, extract_style
from pattern_ai.gateway import Gateway, Status, TenantAiPolicy
from pattern_ai.mock_handlers import HANDLERS
from pattern_ai.planner import plan as run_planner
from pattern_ai.providers import MockProvider
from pattern_ai.registry import MeasurementRegistry, StyleRegistry
from pattern_ai.retrieval import EvidenceBundle, RetrievalQuery, search
from pattern_ai.schemas import contract
from pattern_ai.schemas import errors as schema_errors
from psycopg.types.json import Jsonb
from pydantic import BaseModel, Field

from .. import audit
from ..authz import Action, require
from ..errors import ERROR_RESPONSES, ApiError, FieldError
from ..tenancy import TenantContext
from .projects import SYNTHETIC, Db, _audit_and_outbox, _get_project

router = APIRouter(prefix="/v1/projects", tags=["assistant"], responses=ERROR_RESPONSES)
MAX_INTAKE_CHARS = 8000


# ---------------------------------------------------------------- dependencies


class Registries:
    def __init__(self, directory: str) -> None:
        d = pathlib.Path(directory)
        self.measurements = MeasurementRegistry.load(d / "measurement_registry.json")
        self.style = StyleRegistry.load(d / "style_registry.json")


def get_registries(request: Request) -> Registries:
    r: Registries | None = getattr(request.app.state, "registries", None)
    if r is None:
        raise ApiError(503, "registry_unavailable", "Measurement and style registries are not configured.")
    return r


def get_gateway(request: Request) -> Gateway:
    mode = request.app.state.settings.ai_mode
    if mode != "mock":
        raise ApiError(503, "ai_disabled", "The assistant is disabled for this deployment; enter values manually.")
    return Gateway([MockProvider(handlers=dict(HANDLERS))])


POLICY = TenantAiPolicy(ai_enabled=True, allowed_providers=frozenset({"mock"}))


def _ai_audit(db: Any, ctx: TenantContext, action: str, project_id: uuid.UUID, rec: Any, status: str) -> None:
    """Which provider received which data classes (M4-090) — no text, prompts or values."""
    ok = next((a for a in reversed(rec.attempts) if a.outcome == "ok"), None) if rec is not None else None
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        audit.record(
            conn,
            tenant_id=ctx.tenant_id,
            actor_id=ctx.actor_id,
            action=action,
            aggregate_type="project",
            aggregate_id=project_id,
            summary={
                "status": status,
                "provider": ok.provider if ok else None,
                "model": f"{ok.model}@{ok.model_version}" if ok else None,
                "template": rec.template if rec else None,
                "call_id": rec.call_id if rec else None,
                "input_sha256": rec.input_sha256 if rec else None,
                "data_classes": list(rec.data_classes) if rec else [],
                "redactions": dict(rec.redactions) if rec else {},
            },
            result="success" if status != "rejected" else "failed",
        )


Reg = Annotated[Registries, Depends(get_registries)]


class MeasurementDefOut(BaseModel):
    code: str
    label: str
    required: bool
    minimum_mm: float | None
    maximum_mm: float | None


class StyleDefOut(BaseModel):
    code: str
    label: str
    type: Literal["choice", "flag"]
    values: list[str]
    required: bool


class RegistriesOut(BaseModel):
    measurement_registry: str
    style_registry: str
    measurements: list[MeasurementDefOut]
    style: list[StyleDefOut]


@router.get("/{project_id}/registries", response_model=RegistriesOut, operation_id="project_registries")
def project_registries(
    project_id: uuid.UUID, db: Db, reg: Reg, ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))]
) -> RegistriesOut:
    """Codes, labels, required flags and options for the intake forms (no values)."""
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        project = _get_project(conn, project_id)
    return RegistriesOut(
        measurement_registry=f"{reg.measurements.registry_id}@{reg.measurements.version}",
        style_registry=f"{reg.style.registry_id}@{reg.style.version}",
        measurements=[
            MeasurementDefOut(
                code=d.code, label=d.label, required=d.required, minimum_mm=d.minimum_mm, maximum_mm=d.maximum_mm
            )
            for d in reg.measurements.for_garment(project.garment_family)
        ],
        style=[
            StyleDefOut(code=d.code, label=d.label, type=d.value_type, values=list(d.values), required=d.required)  # type: ignore[arg-type]
            for d in reg.style.defs.values()
        ]
        if reg.style.garment_family == project.garment_family
        else [],
    )


# ---------------------------------------------------------------- intake (P1-044/P1-045)


class IntakeRequest(BaseModel):
    text: str = Field(min_length=1, max_length=MAX_INTAKE_CHARS)


class IssueOut(BaseModel):
    code: str
    field: str
    message: str


class IntakeResponse(BaseModel):
    status: Literal["validated", "needs_clarification", "rejected"]
    draft: dict[str, Any] | None
    issues: list[IssueOut]
    questions: list[str]
    provider: str | None
    template: str | None
    redactions: dict[str, int]


def _intake(out: IntakeOutcome) -> IntakeResponse:
    rec = out.record
    ok = next((a for a in reversed(rec.attempts) if a.outcome == "ok"), None) if rec else None
    return IntakeResponse(
        status=out.status.value,
        draft=out.draft,
        issues=[IssueOut(code=i.code, field=i.field, message=i.message) for i in out.issues],
        questions=out.questions,
        provider=f"{ok.provider}/{ok.model}" if ok else None,
        template=rec.template if rec else None,
        redactions=dict(rec.redactions) if rec else {},
    )


@router.post("/{project_id}/intake/measurements", response_model=IntakeResponse, operation_id="intake_measurements")
def intake_measurements(
    project_id: uuid.UUID,
    body: IntakeRequest,
    db: Db,
    reg: Reg,
    ctx: Annotated[TenantContext, Depends(require(Action.BODY_PROFILE_CREATE))],
    gateway: Annotated[Gateway, Depends(get_gateway)],
) -> IntakeResponse:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        project = _get_project(conn, project_id)
    out = extract_measurements(
        gateway,
        tenant_id=ctx.tenant_id,
        policy=POLICY,
        text=body.text,
        registry=reg.measurements,
        garment_family=project.garment_family,
    )
    _ai_audit(db, ctx, "ai.measurement_intake", project_id, out.record, out.status.value)
    return _intake(out)


@router.post("/{project_id}/intake/style", response_model=IntakeResponse, operation_id="intake_style")
def intake_style(
    project_id: uuid.UUID,
    body: IntakeRequest,
    db: Db,
    reg: Reg,
    ctx: Annotated[TenantContext, Depends(require(Action.STYLE_SPEC_EDIT))],
    gateway: Annotated[Gateway, Depends(get_gateway)],
) -> IntakeResponse:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        _get_project(conn, project_id)
    out = extract_style(gateway, tenant_id=ctx.tenant_id, policy=POLICY, text=body.text, registry=reg.style)
    _ai_audit(db, ctx, "ai.style_intake", project_id, out.record, out.status.value)
    return _intake(out)


# ---------------------------------------------------------------- confirmation


class ConfirmedMeasurement(BaseModel):
    code: str = Field(pattern=r"^[a-z][a-z0-9_]{1,63}$")
    value_mm: float = Field(gt=0, lt=100_000)
    side: Literal["none", "left", "right"] = "none"
    # How the value reached the operator: accepted from text, or typed/edited by hand.
    origin: Literal["customer_text", "manual"]
    evidence_ref: str | None = Field(default=None, max_length=300)
    original_value: float | None = None
    original_unit: Literal["mm", "cm", "in"] | None = None


class ConfirmMeasurementsRequest(BaseModel):
    measurements: list[ConfirmedMeasurement] = Field(min_length=1, max_length=200)


class ConfirmedAttribute(BaseModel):
    code: str = Field(pattern=r"^[a-z][a-z0-9_]{1,63}$")
    value: str | bool
    origin: Literal["text_inference", "manual"]
    evidence_ref: str | None = Field(default=None, max_length=300)


class ConfirmStyleRequest(BaseModel):
    attributes: list[ConfirmedAttribute] = Field(min_length=1, max_length=100)
    notes: str | None = Field(default=None, max_length=4000)


class StoredRecord(BaseModel):
    record_id: uuid.UUID
    revision_id: uuid.UUID
    status: Literal["confirmed"]
    payload: dict[str, Any]


def _reject(field_errors: list[FieldError]) -> None:
    if field_errors:
        raise ApiError(422, "confirmation_invalid", "Some confirmed values are not acceptable.", field_errors)


@router.post(
    "/{project_id}/body-profiles", status_code=201, response_model=StoredRecord, operation_id="body_profile_confirm"
)
def confirm_body_profile(
    project_id: uuid.UUID,
    body: ConfirmMeasurementsRequest,
    db: Db,
    reg: Reg,
    ctx: Annotated[TenantContext, Depends(require(Action.BODY_PROFILE_CREATE))],
) -> StoredRecord:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        project = _get_project(conn, project_id)
    allowed = {d.code: d for d in reg.measurements.for_garment(project.garment_family)}
    errs: list[FieldError] = []
    seen: set[tuple[str, str]] = set()
    for i, m in enumerate(body.measurements):
        if m.code not in allowed:
            errs.append(FieldError(field=f"measurements.{i}.code", code="unknown_code", message="Not in the registry."))
        if (m.code, m.side) in seen:
            errs.append(FieldError(field=f"measurements.{i}", code="duplicate", message="Give each value once."))
        seen.add((m.code, m.side))
    for d in allowed.values():
        if d.required and not any(m.code == d.code for m in body.measurements):
            errs.append(FieldError(field=d.code, code="missing_required", message=f"{d.label} is required."))
    _reject(errs)
    actor = str(ctx.actor_id)
    payload: dict[str, Any] = {
        "profile_id": str(uuid.uuid4()),
        "schema_version": "body-profile/0.1",
        "revision_id": str(uuid.uuid4()),
        "tenant_id": str(ctx.tenant_id),
        "status": "confirmed",
        "captured_at": datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "observations": [],
        "measurements": [
            {
                "code": m.code,
                "value_mm": m.value_mm,
                "side": m.side,
                **({"original_value": m.original_value} if m.original_value is not None else {}),
                **({"original_unit": m.original_unit} if m.original_unit is not None else {}),
                "source": {
                    "kind": m.origin,
                    "confidence": 1.0,
                    **({"evidence_ref": m.evidence_ref} if m.evidence_ref else {}),
                    "confirmed_by": actor,
                },
            }
            for m in body.measurements
        ],
    }
    if e := schema_errors(contract("body-profile"), payload):
        raise ApiError(422, "confirmation_invalid", e[0])
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        conn.execute(
            "INSERT INTO pattern.body_profiles (tenant_id, body_profile_id, project_id, schema_version, payload,"
            " created_by) VALUES (%s,%s,%s,%s,%s,%s)",
            (ctx.tenant_id, payload["profile_id"], project_id, payload["schema_version"], Jsonb(payload), ctx.actor_id),
        )
        # Identifiers only: measurement values never enter audit or events.
        _audit_and_outbox(
            conn,
            ctx,
            "body_profile.confirmed",
            "body_profile",
            uuid.UUID(payload["profile_id"]),
            {"count": len(body.measurements)},
        )
    return StoredRecord(
        record_id=payload["profile_id"], revision_id=payload["revision_id"], status="confirmed", payload=payload
    )


@router.post(
    "/{project_id}/style-specs", status_code=201, response_model=StoredRecord, operation_id="style_spec_confirm"
)
def confirm_style(
    project_id: uuid.UUID,
    body: ConfirmStyleRequest,
    db: Db,
    reg: Reg,
    ctx: Annotated[TenantContext, Depends(require(Action.STYLE_SPEC_EDIT))],
) -> StoredRecord:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        project = _get_project(conn, project_id)
    if project.garment_family != reg.style.garment_family:
        raise ApiError(422, "garment_family_mismatch", "No style registry for this garment family.")
    errs: list[FieldError] = []
    codes = [a.code for a in body.attributes]
    for i, a in enumerate(body.attributes):
        d = reg.style.defs.get(a.code)
        if d is None:
            errs.append(FieldError(field=f"attributes.{i}.code", code="unknown_code", message="Not in the registry."))
        elif d.value_type == "choice" and a.value not in d.values:
            errs.append(
                FieldError(field=f"attributes.{i}.value", code="unknown_option", message="Not an allowed option.")
            )
        elif d.value_type == "flag" and not isinstance(a.value, bool):
            errs.append(FieldError(field=f"attributes.{i}.value", code="flag_expected", message="Yes or no."))
        if codes.count(a.code) > 1:
            errs.append(FieldError(field=f"attributes.{i}", code="duplicate", message="Give each attribute once."))
    for d in reg.style.defs.values():
        if d.required and d.code not in codes:
            errs.append(FieldError(field=d.code, code="missing_required", message=f"{d.label} is required."))
    _reject(errs)
    payload: dict[str, Any] = {
        "style_spec_id": str(uuid.uuid4()),
        "schema_version": "style-spec/0.1",
        "revision_id": str(uuid.uuid4()),
        "tenant_id": str(ctx.tenant_id),
        "garment_family": project.garment_family,
        "status": "confirmed",
        "attributes": [
            {
                "code": a.code,
                "value": a.value,
                "source_kind": a.origin,
                "confidence": 1.0,
                **({"evidence_ref": a.evidence_ref} if a.evidence_ref else {}),
                "confirmed": True,
            }
            for a in body.attributes
        ],
        **({"notes": body.notes} if body.notes else {}),
    }
    if e := schema_errors(contract("style-spec"), payload):
        raise ApiError(422, "confirmation_invalid", e[0])
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        conn.execute(
            "INSERT INTO pattern.style_specs (tenant_id, style_spec_id, project_id, schema_version, payload,"
            " created_by) VALUES (%s,%s,%s,%s,%s,%s)",
            (
                ctx.tenant_id,
                payload["style_spec_id"],
                project_id,
                payload["schema_version"],
                Jsonb(payload),
                ctx.actor_id,
            ),
        )
        _audit_and_outbox(
            conn, ctx, "style_spec.confirmed", "style_spec", uuid.UUID(payload["style_spec_id"]), {"count": len(codes)}
        )
    return StoredRecord(
        record_id=payload["style_spec_id"], revision_id=payload["revision_id"], status="confirmed", payload=payload
    )


def _latest(conn: Any, table: str, key: str, project_id: uuid.UUID) -> dict[str, Any] | None:
    row = conn.execute(
        f"SELECT payload FROM pattern.{table} WHERE project_id = %s ORDER BY created_at DESC, {key} DESC LIMIT 1",  # noqa: S608 - constant identifiers
        (project_id,),
    ).fetchone()
    return None if row is None else dict(row["payload"])


@router.get("/{project_id}/body-profiles/latest", response_model=StoredRecord, operation_id="body_profile_latest")
def latest_body_profile(
    project_id: uuid.UUID, db: Db, ctx: Annotated[TenantContext, Depends(require(Action.BODY_PROFILE_VIEW_SENSITIVE))]
) -> StoredRecord:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        _get_project(conn, project_id)
        p = _latest(conn, "body_profiles", "body_profile_id", project_id)
        if p is not None:
            # Sensitive-data view (M4-120): who saw which profile, never the values.
            audit.record(
                conn,
                tenant_id=ctx.tenant_id,
                actor_id=ctx.actor_id,
                action="body_profile.viewed",
                aggregate_type="body_profile",
                aggregate_id=uuid.UUID(p["profile_id"]),
            )
    if p is None:
        raise ApiError(404, "not_found", "No confirmed body profile yet.")
    return StoredRecord(record_id=p["profile_id"], revision_id=p["revision_id"], status="confirmed", payload=p)


@router.get("/{project_id}/style-specs/latest", response_model=StoredRecord, operation_id="style_spec_latest")
def latest_style(
    project_id: uuid.UUID, db: Db, ctx: Annotated[TenantContext, Depends(require(Action.PROJECT_VIEW))]
) -> StoredRecord:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        _get_project(conn, project_id)
        p = _latest(conn, "style_specs", "style_spec_id", project_id)
    if p is None:
        raise ApiError(404, "not_found", "No confirmed style yet.")
    return StoredRecord(record_id=p["style_spec_id"], revision_id=p["revision_id"], status="confirmed", payload=p)


# ---------------------------------------------------------------- plan review (P1-046)


class PlanRequest(BaseModel):
    notes: str = Field(default="", max_length=2000)


class EvidenceOut(BaseModel):
    kind: str
    code: str
    version: int
    ref: dict[str, str]
    tenant_scope: str
    rights_record_id: uuid.UUID
    restriction_labels: list[str]
    score: dict[str, float | None]
    compatibility: list[str]
    label: str | None


class Module2Check(BaseModel):
    available: bool
    valid: bool | None
    errors: list[dict[str, Any]]
    clarifications: list[dict[str, Any]]
    note: str


class PlanResponse(BaseModel):
    status: Literal["validated", "needs_clarification", "rejected"]
    plan: dict[str, Any] | None
    errors: list[str]
    warnings: list[str]
    evidence: list[EvidenceOut]
    considered: int
    incompatible: int
    module2: Module2Check
    synthetic: bool
    body_profile_revision_id: str
    style_spec_revision_id: str


def _evidence(bundles: list[EvidenceBundle]) -> list[EvidenceOut]:
    return [
        EvidenceOut(
            kind=i.kind,
            code=i.code,
            version=i.version,
            ref=i.ref,
            tenant_scope=i.tenant_scope,
            rights_record_id=i.rights_record_id,
            restriction_labels=list(i.restriction_labels),
            score={
                "structured": i.score.structured,
                "lexical": i.score.lexical,
                "vector": i.score.vector,
                "total": i.score.total,
            },
            compatibility=list(i.compatibility),
            label=i.manifest.get("label"),
        )
        for b in bundles
        for i in b.items
    ]


def module2_check(
    kernel_cli: str, synthetic: bool, plan: dict[str, Any], body: dict[str, Any], style: dict[str, Any]
) -> Module2Check:
    """Independent Module 2 validation. Phase 1 has only the synthetic catalogue in the kernel."""
    if not synthetic:
        return Module2Check(
            available=False,
            valid=None,
            errors=[],
            clarifications=[],
            note="Module 2 catalogue for non-synthetic assets arrives with P1-051.",
        )
    if not kernel_cli or not os.path.isfile(kernel_cli):
        return Module2Check(
            available=False, valid=None, errors=[], clarifications=[], note="Kernel verifier is not configured."
        )
    with tempfile.TemporaryDirectory(prefix="plan-check-") as d:
        paths = []
        for name, doc in (("plan", plan), ("body", body), ("style", style)):
            p = os.path.join(d, f"{name}.json")
            with open(p, "w", encoding="utf-8") as fh:
                json.dump(doc, fh)
            paths.append(p)
        proc = subprocess.run(  # noqa: S603 - fixed binary, argument list, no shell
            [kernel_cli, "validate-plan-synthetic", *paths],
            capture_output=True,
            timeout=30,
            check=False,
            env={"PATH": "/usr/bin:/bin"},
        )
    try:
        out = json.loads(proc.stdout)
    except json.JSONDecodeError:
        return Module2Check(
            available=False, valid=None, errors=[], clarifications=[], note="Kernel produced no result."
        )
    return Module2Check(
        available=True,
        valid=bool(out.get("valid")),
        errors=list(out.get("errors", []))
        + ([{"rule_id": "PARSE", "message": out["parse_error"]}] if out.get("parse_error") else []),
        clarifications=list(out.get("clarifications", [])),
        note="Checked against the SYNTHETIC catalogue only.",
    )


@router.post("/{project_id}/plans", response_model=PlanResponse, operation_id="plans_propose")
def propose_plan(
    project_id: uuid.UUID,
    body: PlanRequest,
    request: Request,
    db: Db,
    ctx: Annotated[TenantContext, Depends(require(Action.GENERATION_RUN))],
    gateway: Annotated[Gateway, Depends(get_gateway)],
) -> PlanResponse:
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        project = _get_project(conn, project_id)
        profile = _latest(conn, "body_profiles", "body_profile_id", project_id)
        style = _latest(conn, "style_specs", "style_spec_id", project_id)
    missing = [n for n, v in (("body profile", profile), ("style", style)) if v is None]
    if profile is None or style is None:
        raise ApiError(409, "inputs_not_confirmed", f"Confirm the {' and '.join(missing)} before planning.")
    synthetic = SYNTHETIC in project.restriction_labels
    attrs = {a["code"]: a["value"] for a in style["attributes"]}
    meas = {m["code"]: m["value_mm"] for m in profile["measurements"] if m.get("side", "none") == "none"}
    from pattern_ai.db import TenantDb  # noqa: PLC0415 - same DSN, retrieval's own tenant transaction

    tdb = TenantDb(db.dsn, db.app_role)
    fit = attrs.get("fit_category")
    queries = [
        RetrievalQuery(
            kind="block_template",
            garment_family=project.garment_family,
            fit_category=fit if isinstance(fit, str) else None,
            measurements_mm=meas,
            allow_synthetic=synthetic,
            k=5,
        ),
        RetrievalQuery(kind="alteration_rule", garment_family=project.garment_family, allow_synthetic=synthetic, k=10),
    ]
    today: date = request.app.state.settings.today_override or date.today()
    bundles = [search(tdb, ctx.tenant_id, q, today=today) for q in queries]
    out = run_planner(
        gateway,
        tenant_id=ctx.tenant_id,
        policy=POLICY,
        body_profile=profile,
        style_spec=style,
        bundles=bundles,
        notes=body.notes,
    )
    m2 = (
        module2_check(request.app.state.settings.kernel_cli, synthetic, out.plan, profile, style)
        if out.plan is not None
        else Module2Check(available=False, valid=None, errors=[], clarifications=[], note="No plan to check.")
    )
    plan_doc = out.plan or {}
    _ai_audit(db, ctx, "ai.plan_proposal", project_id, out.record, out.status.value)
    with db.tenant_tx(ctx.tenant_id, ctx.actor_id) as conn:
        audit.record(
            conn,
            tenant_id=ctx.tenant_id,
            actor_id=ctx.actor_id,
            action="plan.proposed",
            aggregate_type="project",
            aggregate_id=project_id,
            summary={
                "status": out.status.value,
                "plan_id": plan_doc.get("plan_id"),
                "block_revision_id": (plan_doc.get("block") or {}).get("revision_id"),
                "prompt_version": (plan_doc.get("provenance") or {}).get("prompt_version"),
                "module2_valid": m2.valid,
                "evidence_count": sum(len(b.items) for b in bundles),
            },
        )
    return PlanResponse(
        status=out.status.value,
        plan=out.plan,
        errors=out.errors,
        warnings=out.warnings,
        evidence=_evidence(bundles),
        considered=sum(b.considered for b in bundles),
        incompatible=sum(b.incompatible for b in bundles),
        module2=m2,
        synthetic=synthetic,
        body_profile_revision_id=profile["revision_id"],
        style_spec_revision_id=style["revision_id"],
    )


__all__ = ["Status", "router"]
