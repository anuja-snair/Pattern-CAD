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
