"""Deterministic stand-ins for model behaviour (development, tests, eval baselines).

These are *not* extraction quality claims: they implement a literal
"label/code: number unit" reader over the allow-lists sent in the request so
the full pipeline (gateway → domain checks → drafts) runs offline and
reproducibly. Real-model accuracy is measured by the evaluation suite (P1-040)
against SME-agreed thresholds.
"""

from __future__ import annotations

import re
from typing import Any

from .providers import ProviderRequest

_NUM_UNIT = r"(\d+(?:\.\d+)?)\s*(mm|cm|in(?:ch(?:es)?)?|\")"
_KIND_WORDS = {"finished_garment": ("finished", "garment"), "ease": ("ease",)}


def _names(item: dict[str, Any]) -> list[str]:
    label = item["label"].lower()
    code = item["code"].replace("_", " ")
    # Synthetic registry labels carry a "Synthetic" marker; customers would not type it.
    names = {code, label, re.sub(r"\bsynthetic\s+", "", label), re.sub(r"\bsynthetic\s+", "", code)}
    return sorted(names, key=len, reverse=True)


def measurement_handler(req: ProviderRequest) -> dict[str, Any]:
    text: str = req.payload["untrusted_evidence"]["text"]
    low = text.lower()
    out = []
    for item in req.payload["allowed_codes"]:
        for name in _names(item):
            for m in re.finditer(re.escape(name) + r"\W{0,3}(?:is|=|:)?\s*" + _NUM_UNIT, low):
                unit = m.group(2)
                unit = "in" if unit.startswith("in") or unit == '"' else unit
                start = max(0, m.start() - 25)
                window = low[start : m.start()]
                kind = next((k for k, ws in _KIND_WORDS.items() if any(w in window for w in ws)), "body")
                out.append(
                    {
                        "code": item["code"],
                        "value": float(m.group(1)),
                        "unit": unit,
                        "kind": kind,
                        "confidence": 0.8,
                        "evidence": text[m.start() : m.end()],
                    }
                )
            if any(c["code"] == item["code"] for c in out):
                break
    return {"candidates": out, "questions": []}


def style_handler(req: ProviderRequest) -> dict[str, Any]:
    text: str = req.payload["untrusted_evidence"]["text"]
    low = text.lower()
    attrs = []
    for item in req.payload["allowed_attributes"]:
        if item["type"] == "choice":
            for v in item["values"]:
                phrase = v.replace("_", " ")
                found = re.search(r"\b" + re.escape(phrase) + r"\b", low)
                i = found.start() if found else -1
                if i >= 0:
                    attrs.append(
                        {"code": item["code"], "value": v, "confidence": 0.7, "evidence": text[i : i + len(phrase)]}
                    )
        elif item["type"] == "flag":
            phrase = item["label"].lower()
            i = low.find(phrase)
            if i >= 0:
                negated = re.search(r"\b(no|without)\s+$", low[max(0, i - 9) : i]) is not None
                attrs.append(
                    {
                        "code": item["code"],
                        "value": not negated,
                        "confidence": 0.7,
                        "evidence": text[i : i + len(phrase)],
                    }
                )
    family = req.payload["garment_family"] if req.payload["garment_family"] in low or "trousers" in low else "unknown"
    return {"garment_family": family, "attributes": attrs, "questions": []}


HANDLERS = {"measurement_extraction": measurement_handler, "style_extraction": style_handler}


def planner_handler(req: ProviderRequest) -> dict[str, Any]:
    """Pick the top-ranked block and its own recipe; add only rules without inputs.

    Values for rule inputs are never invented — a rule needing an input is left
    for the operator/SME to choose.
    """
    p = req.payload
    blocks = [e for e in p["evidence_bundle"] if e["kind"] == "block_template"]
    best = max(blocks, key=lambda e: (e["score"], e["code"]))
    rules = [
        {"rule": e["ref"], "parameters": {}, "reason": f"Selected rule {e['code']}", "evidence_refs": [e["code"]]}
        for e in p["evidence_bundle"]
        if e["kind"] == "alteration_rule" and not e["facts"].get("required_inputs")
    ]
    return {
        "plan_id": "00000000-0000-4000-8000-000000000001",
        "schema_version": "generation-plan/0.1",
        "tenant_id": p["tenant_id"],
        "body_profile_revision_id": p["body_profile_revision_id"],
        "style_spec_revision_id": p["style_spec_revision_id"],
        "block": best["ref"],
        "recipe": best["facts"]["recipe_ref"],
        "alterations": rules,
        "warnings": [],
        "status": "draft",
        "provenance": {
            "model_provider": "mock",
            "model_id": "deterministic-mock",
            "prompt_version": "pattern_planner@1",
            "created_at": "2026-10-11T00:00:00Z",
        },
    }


HANDLERS["pattern_planning"] = planner_handler


def _garment_intake(req: ProviderRequest) -> dict[str, Any]:
    from .garment_intake import garment_intake_handler

    return garment_intake_handler(req)


HANDLERS["garment_intake"] = _garment_intake


def _pattern_edit(req: ProviderRequest) -> dict[str, Any]:
    from .pattern_edit import pattern_edit_handler

    return pattern_edit_handler(req)


HANDLERS["pattern_edit"] = _pattern_edit
