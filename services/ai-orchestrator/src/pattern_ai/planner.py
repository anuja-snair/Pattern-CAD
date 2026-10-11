"""Schema-constrained pattern planner (P1-039; M3-023, M3-080, M3-140).

Inputs: a *confirmed* BodyProfile, a *confirmed* StyleSpec and evidence bundles
from rights-filtered retrieval. Output: a ``PatternGenerationPlan`` that

* is valid against ``contracts/json-schema/pattern-generation-plan``;
* references only ``{id, revision_id}`` pairs present in the evidence bundles
  (the recipe must be the chosen block's own recipe);
* uses only the parameters each chosen rule declares (``required_inputs``),
  within the rule's ``maximum_adjustment_mm``;
* contains no coordinates, formulas or code (firewall);
* is at most ``validated`` — Module 2 independently validates it again before
  any generation, and only a Pattern SME approves results.
"""

from __future__ import annotations

import uuid
from dataclasses import dataclass, field
from datetime import UTC, datetime
from typing import Any

from .firewall import injection_markers, scan
from .gateway import Gateway, GatewayRecord, Status, TenantAiPolicy
from .prompts import PATTERN_PLANNER
from .retrieval import EvidenceBundle, EvidenceItem
from .schemas import contract
from .schemas import errors as schema_errors

PLAN_SCHEMA_VERSION = "generation-plan/0.1"


@dataclass
class PlanOutcome:
    status: Status
    plan: dict[str, Any] | None
    errors: list[str] = field(default_factory=list)
    warnings: list[str] = field(default_factory=list)
    record: GatewayRecord | None = None


def _key(ref: dict[str, Any]) -> tuple[str, str]:
    return (str(ref.get("id")), str(ref.get("revision_id")))


def _index(bundles: list[EvidenceBundle], kind: str) -> dict[tuple[str, str], EvidenceItem]:
    return {_key(i.ref): i for b in bundles if b.query.kind == kind for i in b.items}


def check_plan(
    plan: Any,
    *,
    tenant_id: uuid.UUID,
    body_profile: dict[str, Any],
    style_spec: dict[str, Any],
    bundles: list[EvidenceBundle],
) -> list[str]:
    """Every rule the planner output must satisfy. Pure; used as the gateway domain check."""
    errs = scan(plan)
    if errs:
        return errs
    blocks = _index(bundles, "block_template")
    rules = _index(bundles, "alteration_rule")
    if str(plan.get("tenant_id")) != str(tenant_id):
        errs.append("tenant_id: must be the requesting tenant")
    if plan.get("body_profile_revision_id") != body_profile["revision_id"]:
        errs.append("body_profile_revision_id: must be the confirmed body profile revision")
    if plan.get("style_spec_revision_id") != style_spec["revision_id"]:
        errs.append("style_spec_revision_id: must be the confirmed style spec revision")
    block = blocks.get(_key(plan.get("block", {})))
    if block is None:
        errs.append("block: not an ID from the evidence bundle")
    else:
        recipe = block.manifest.get("recipe_ref") or {}
        if _key(plan.get("recipe", {})) != _key(recipe):
            errs.append("recipe: must be the chosen block's recipe")
    method = ((block.manifest.get("drafting_method") or {}).get("method_id")) if block else None
    chosen: set[str] = set()
    for i, a in enumerate(plan.get("alterations", [])):
        p = f"alterations/{i}"
        rule = rules.get(_key(a.get("rule", {})))
        if rule is None:
            errs.append(f"{p}/rule: not an ID from the evidence bundle")
            continue
        rid = str(rule.manifest.get("rule_id"))
        if rid in chosen:
            errs.append(f"{p}/rule: selected twice")
        chosen.add(rid)
        if method and method not in (rule.manifest.get("compatible_method_ids") or []):
            errs.append(f"{p}/rule: not compatible with the block's drafting method")
        declared = set(rule.manifest.get("required_inputs") or [])
        given = set((a.get("parameters") or {}).keys())
        if given != declared:
            errs.append(f"{p}/parameters: must be exactly the rule's declared inputs {sorted(declared)}")
        limit = rule.manifest.get("maximum_adjustment_mm")
        for name, v in (a.get("parameters") or {}).items():
            if isinstance(v, bool) or not isinstance(v, int | float):
                errs.append(f"{p}/parameters/{name}: must be a number")
            elif limit is not None and abs(v) > float(limit):
                errs.append(f"{p}/parameters/{name}: exceeds the rule's maximum adjustment")
    for i, a in enumerate(plan.get("alterations", [])):
        rule = rules.get(_key(a.get("rule", {})))
        if rule is not None and chosen & {str(x) for x in rule.manifest.get("conflicts_with_rule_ids") or []}:
            errs.append(f"alterations/{i}/rule: conflicts with another selected rule")
    if plan.get("retrieved_fit_case_refs"):
        fits = _index(bundles, "fit_case")
        for i, r in enumerate(plan["retrieved_fit_case_refs"]):
            if _key(r) not in fits:
                errs.append(f"retrieved_fit_case_refs/{i}: not an ID from the evidence bundle")
    return errs


def _evidence_payload(bundles: list[EvidenceBundle]) -> list[dict[str, Any]]:
    keep = (
        "garment_family",
        "drafting_method",
        "fit_category",
        "recipe_ref",
        "required_inputs",
        "maximum_adjustment_mm",
        "compatible_method_ids",
        "conflicts_with_rule_ids",
        "label",
        "description",
    )
    return [
        {
            "kind": i.kind,
            "ref": i.ref,
            "code": i.code,
            "score": i.score.total,
            "facts": {k: i.manifest[k] for k in keep if k in i.manifest},
        }
        for b in bundles
        for i in b.items
    ]


def plan(
    gateway: Gateway,
    *,
    tenant_id: uuid.UUID,
    policy: TenantAiPolicy,
    body_profile: dict[str, Any],
    style_spec: dict[str, Any],
    bundles: list[EvidenceBundle],
    notes: str = "",
) -> PlanOutcome:
    if body_profile.get("status") != "confirmed" or style_spec.get("status") != "confirmed":
        return PlanOutcome(
            Status.NEEDS_CLARIFICATION,
            None,
            ["Body profile and style must be confirmed by a person before planning."],
        )
    if not any(b.query.kind == "block_template" and b.items for b in bundles):
        return PlanOutcome(Status.NEEDS_CLARIFICATION, None, ["No approved, licensed, compatible block was found."])
    warnings = [f"Ignored instruction-like text in notes: '{m}'" for m in injection_markers(notes)]

    def domain_check(value: Any) -> tuple[list[str], bool]:
        return (
            check_plan(value, tenant_id=tenant_id, body_profile=body_profile, style_spec=style_spec, bundles=bundles),
            False,
        )

    res = gateway.run(
        tenant_id=tenant_id,
        policy=policy,
        template=PATTERN_PLANNER,
        output_schema=contract("pattern-generation-plan"),
        payload={
            "tenant_id": str(tenant_id),
            "body_profile_revision_id": body_profile["revision_id"],
            "style_spec_revision_id": style_spec["revision_id"],
            "garment_family": style_spec["garment_family"],
            "style": {a["code"]: a["value"] for a in style_spec["attributes"]},
            # Codes only: the planner chooses among compatible assets; values stay server-side.
            "measurement_codes": sorted(m["code"] for m in body_profile["measurements"]),
            "evidence_bundle": _evidence_payload(bundles),
            "untrusted_evidence": {"notes": notes[:2000]},
        },
        data_classes=("style_attributes", "measurement_codes"),
        domain_check=domain_check,
    )
    if res.status is not Status.VALIDATED or res.output is None:
        return PlanOutcome(Status.REJECTED, None, list(res.errors) or [res.record.reason], warnings, res.record)
    plan_doc = dict(res.output)
    ok = next(a for a in reversed(res.record.attempts) if a.outcome == "ok")
    # The server, not the model, sets provenance and status.
    plan_doc["status"] = "validated"
    plan_doc["schema_version"] = PLAN_SCHEMA_VERSION
    plan_doc["provenance"] = {
        "model_provider": ok.provider,
        "model_id": f"{ok.model}@{ok.model_version}",
        "prompt_version": PATTERN_PLANNER.ref,
        "created_at": datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
    }
    plan_doc["warnings"] = sorted(set(plan_doc.get("warnings", [])) | set(warnings))
    errs = schema_errors(contract("pattern-generation-plan"), plan_doc)
    if errs:
        return PlanOutcome(Status.REJECTED, None, errs, warnings, res.record)
    return PlanOutcome(Status.VALIDATED, plan_doc, [], plan_doc["warnings"], res.record)
