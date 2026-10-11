"""Text measurement and style intake (P1-037; M3-021, M3-022, M3-100).

The model proposes; deterministic code decides what becomes a *draft*:

* only registry codes survive; every value must be quoted in the source text;
* units are converted here (exact factors), never by the model;
* body measurements are separated from finished-garment measurements and ease;
* contradictions are reported, never resolved; implausible values are flagged;
* missing required measurements/attributes become questions, asked one at a time;
* everything is unconfirmed (``needs_confirmation``) — a person confirms.

No defaults, no imputation: a value absent from the text stays absent.
"""

from __future__ import annotations

import re
import uuid
from dataclasses import dataclass, field
from typing import Any

from .gateway import Gateway, GatewayRecord, Status, TenantAiPolicy
from .prompts import MEASUREMENT_INTAKE, STYLE_INTAKE
from .registry import MeasurementRegistry, StyleRegistry
from .schemas import MEASUREMENT_DRAFT_V1, STYLE_DRAFT_V1, contract
from .schemas import errors as schema_errors

MAX_INPUT_CHARS = 8000
UNIT_TO_MM = {"mm": 1.0, "cm": 10.0, "in": 25.4}


@dataclass(frozen=True)
class Issue:
    code: str  # unknown_code | unsupported_evidence | contradiction | implausible_value | non_body_measurement | ...
    field: str
    message: str


@dataclass
class IntakeOutcome:
    status: Status
    draft: dict[str, Any] | None
    issues: list[Issue] = field(default_factory=list)
    questions: list[str] = field(default_factory=list)
    record: GatewayRecord | None = None

    @property
    def next_question(self) -> str | None:
        """One clear question at a time (M3-022)."""
        return self.questions[0] if self.questions else None


def _norm(s: str) -> str:
    return re.sub(r"\s+", " ", s).strip().lower()


def _number_in(evidence: str, value: float) -> bool:
    for tok in re.findall(r"\d+(?:[.,]\d+)?", evidence):
        if abs(float(tok.replace(",", ".")) - value) < 1e-9:
            return True
    return False


def _evidence_ok(text: str, evidence: str) -> bool:
    return bool(evidence.strip()) and _norm(evidence) in _norm(text)


def _too_long(text: str) -> IntakeOutcome | None:
    if len(text) > MAX_INPUT_CHARS:
        return IntakeOutcome(
            Status.REJECTED,
            None,
            [Issue("input_too_long", "text", f"Intake text is limited to {MAX_INPUT_CHARS} characters.")],
            ["Please send the measurements in a shorter message."],
        )
    return None


def extract_measurements(
    gateway: Gateway,
    *,
    tenant_id: uuid.UUID,
    policy: TenantAiPolicy,
    text: str,
    registry: MeasurementRegistry,
    garment_family: str,
) -> IntakeOutcome:
    if (early := _too_long(text)) is not None:
        return early
    allowed = {d.code for d in registry.for_garment(garment_family)}

    def domain_check(value: Any) -> tuple[list[str], bool]:
        errs = []
        for i, c in enumerate(value["candidates"]):
            if c["code"] not in allowed:
                errs.append(f"candidates/{i}/code: '{c['code']}' is not an allowed code")
            elif not _evidence_ok(text, c["evidence"]) or not _number_in(c["evidence"], c["value"]):
                errs.append(f"candidates/{i}/evidence: must quote the source text containing the value")
        return errs, bool(value["questions"])

    res = gateway.run(
        tenant_id=tenant_id,
        policy=policy,
        template=MEASUREMENT_INTAKE,
        output_schema=MEASUREMENT_DRAFT_V1,
        payload={
            "garment_family": garment_family,
            "allowed_codes": registry.allow_list(garment_family),
            "allowed_units": sorted(UNIT_TO_MM),
            "untrusted_evidence": {"text": text},
        },
        data_classes=("body_measurements_text",),
        domain_check=domain_check,
    )
    if res.status is Status.REJECTED or res.output is None:
        return IntakeOutcome(
            Status.REJECTED,
            None,
            [Issue("extraction_failed", "text", res.record.reason)],
            ["I could not read the measurements reliably. Please enter them in the measurement form."],
            res.record,
        )
    out = res.output
    issues: list[Issue] = []
    questions: list[str] = list(out["questions"])
    by_key: dict[tuple[str, str], list[dict[str, Any]]] = {}
    for c in out["candidates"]:
        d = registry.defs[c["code"]]
        if c["kind"] != "body":
            issues.append(
                Issue(
                    "non_body_measurement",
                    c["code"],
                    f"'{c['evidence']}' reads as a {c['kind'].replace('_', ' ')} value, not a body measurement.",
                )
            )
            questions.append(f"For {d.label}, what is the body measurement (not the finished garment or ease)?")
            continue
        mm = round(c["value"] * UNIT_TO_MM[c["unit"]], 6)
        m = {
            "code": c["code"],
            "value_mm": mm,
            "side": c.get("side", "none"),
            "original_value": c["value"],
            "original_unit": c["unit"],
            "source": {"kind": "customer_text", "confidence": c["confidence"], "evidence_ref": c["evidence"][:300]},
        }
        by_key.setdefault((c["code"], m["side"]), []).append(m)
    measurements = []
    for (code, _side), ms in sorted(by_key.items()):
        d = registry.defs[code]
        values = {m["value_mm"] for m in ms}
        if len(values) > 1:
            shown = ", ".join(f"{m['original_value']} {m['original_unit']}" for m in ms)
            issues.append(Issue("contradiction", code, f"{d.label} was given as {shown}."))
            questions.append(f"{d.label} was given more than once ({shown}). Which value is correct?")
            continue
        m = ms[0]
        if (d.minimum_mm is not None and m["value_mm"] < d.minimum_mm) or (
            d.maximum_mm is not None and m["value_mm"] > d.maximum_mm
        ):
            issues.append(
                Issue("implausible_value", code, f"{d.label} = {m['value_mm']} mm is outside the registry range.")
            )
            questions.append(f"Please re-check {d.label}: {m['original_value']} {m['original_unit']} looks unusual.")
        measurements.append(m)
    present = {m["code"] for m in measurements} | {i.field for i in issues if i.code == "contradiction"}
    for d in registry.for_garment(garment_family):
        if d.required and d.code not in present and not any(i.field == d.code for i in issues):
            questions.append(f"What is the {d.label}? Please include the unit (cm, mm or in).")
    draft = {
        "profile_id": str(uuid.uuid4()),
        "schema_version": "body-profile/0.1",
        "revision_id": str(uuid.uuid4()),
        "tenant_id": str(tenant_id),
        "status": "needs_confirmation",
        "measurements": measurements,
        "observations": [],
    }
    errs = schema_errors(contract("body-profile"), draft)
    if errs:  # defensive: post-processing must always produce a contract-valid draft
        raise AssertionError(errs)
    status = Status.NEEDS_CLARIFICATION if questions else Status.VALIDATED
    return IntakeOutcome(status, draft, issues, _dedupe(questions), res.record)


def _dedupe(qs: list[str]) -> list[str]:
    return list(dict.fromkeys(qs))


def extract_style(
    gateway: Gateway,
    *,
    tenant_id: uuid.UUID,
    policy: TenantAiPolicy,
    text: str,
    registry: StyleRegistry,
) -> IntakeOutcome:
    if (early := _too_long(text)) is not None:
        return early

    def domain_check(value: Any) -> tuple[list[str], bool]:
        errs = []
        for i, a in enumerate(value["attributes"]):
            d = registry.defs.get(a["code"])
            if d is None:
                errs.append(f"attributes/{i}/code: '{a['code']}' is not an allowed attribute")
            elif d.value_type == "choice" and a["value"] not in d.values:
                errs.append(f"attributes/{i}/value: not an allowed option for {d.code}")
            elif d.value_type == "flag" and not isinstance(a["value"], bool):
                errs.append(f"attributes/{i}/value: {d.code} is a yes/no attribute")
            elif not _evidence_ok(text, a["evidence"]):
                errs.append(f"attributes/{i}/evidence: must quote the source text")
        return errs, bool(value["questions"])

    res = gateway.run(
        tenant_id=tenant_id,
        policy=policy,
        template=STYLE_INTAKE,
        output_schema=STYLE_DRAFT_V1,
        payload={
            "garment_family": registry.garment_family,
            "allowed_attributes": registry.allow_list(),
            "untrusted_evidence": {"text": text},
        },
        data_classes=("style_text",),
        domain_check=domain_check,
    )
    if res.status is Status.REJECTED or res.output is None:
        return IntakeOutcome(
            Status.REJECTED,
            None,
            [Issue("extraction_failed", "text", res.record.reason)],
            ["I could not read the style reliably. Please choose the options in the style form."],
            res.record,
        )
    out = res.output
    issues: list[Issue] = []
    questions = list(out["questions"])
    if out["garment_family"] != registry.garment_family:
        issues.append(Issue("garment_family_mismatch", "garment_family", f"Text suggests '{out['garment_family']}'."))
        questions.insert(0, f"Is this order for a {registry.garment_family}?")
    by_code: dict[str, list[dict[str, Any]]] = {}
    for a in out["attributes"]:
        by_code.setdefault(a["code"], []).append(a)
    attributes = []
    for code, items in sorted(by_code.items()):
        d = registry.defs[code]
        if len({repr(a["value"]) for a in items}) > 1:
            issues.append(Issue("contradiction", code, f"{d.label} has conflicting values."))
            questions.append(f"Which {d.label.lower()} do you want: {', '.join(str(a['value']) for a in items)}?")
            continue
        a = items[0]
        attributes.append(
            {
                "code": code,
                "value": a["value"],
                "source_kind": "text_inference",
                "confidence": a["confidence"],
                "evidence_ref": a["evidence"][:300],
                "confirmed": False,
            }
        )
    present = set(by_code)
    for d in registry.defs.values():
        if d.required and d.code not in present:
            opts = f" ({', '.join(d.values)})" if d.values else ""
            questions.append(f"Which {d.label.lower()} would you like{opts}?")
    draft = {
        "style_spec_id": str(uuid.uuid4()),
        "schema_version": "style-spec/0.1",
        "revision_id": str(uuid.uuid4()),
        "tenant_id": str(tenant_id),
        "garment_family": registry.garment_family,
        "status": "needs_confirmation",
        "attributes": attributes,
    }
    errs = schema_errors(contract("style-spec"), draft)
    if errs:
        raise AssertionError(errs)
    status = Status.NEEDS_CLARIFICATION if questions else Status.VALIDATED
    return IntakeOutcome(status, draft, issues, _dedupe(questions), res.record)
