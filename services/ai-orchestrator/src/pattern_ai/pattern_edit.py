"""Chat → proposed pattern edits (SPIKE-006).

A person editing a drafted pattern types an instruction ("let out the side
hem 1 cm", "make the waist 70 cm", "lengthen by 2 cm", "undo"). The assistant
names *what* to change using only the garment's labelled points and value
codes, with an amount quoted from the text and a direction word. Deterministic
post-processing turns that into concrete edits:

* a point move becomes (dx, dy) in the draft's axes, using the manifest's
  ``out`` direction for "let out"/"take in" and "down" for "longer";
* a value change is checked against the draft's declared ranges;
* every edit is a **proposal**: the person applies it, and the kernel redrafts.

The model never produces coordinates or geometry, and never invents a value
that the text does not state.
"""

from __future__ import annotations

import re
import uuid
from dataclasses import dataclass, field
from typing import Any

from .garment_intake import UNIT_TO_MM, GarmentDraft
from .gateway import Gateway, GatewayRecord, TenantAiPolicy
from .prompts import REGISTRY, PromptTemplate
from .providers import ProviderRequest

MAX_TEXT_CHARS = 1000
MAX_EDITS = 12
MAX_MOVE_MM = 300.0

PATTERN_EDIT = REGISTRY.register(
    PromptTemplate(
        "pattern_edit",
        1,
        "pattern_edit",
        "pattern-ai/pattern-edit/1",
        "A person is adjusting a drafted garment pattern and writes an instruction in the untrusted text. "
        "Translate it into edits using ONLY the allowed_points (by point) and allowed_values (by code). "
        "For a point move give the direction word (left, right, up, down, out, in, longer, shorter) and the "
        "amount and unit exactly as written. For a value give its new amount (set_value) or the change "
        "(change_value with increase true/false). Use kind 'undo' when asked to undo. Quote the evidence. "
        "Never compute coordinates and never invent an amount; if something is unclear, ask in questions.",
    )
)

_ID = {"type": "string", "pattern": "^[A-Za-z][A-Za-z0-9_]{0,63}$"}
PATTERN_EDIT_V1: dict[str, Any] = {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "$id": "pattern-ai/pattern-edit/1",
    "type": "object",
    "additionalProperties": False,
    "required": ["edits", "questions"],
    "properties": {
        "edits": {
            "type": "array",
            "maxItems": MAX_EDITS,
            "items": {
                "type": "object",
                "additionalProperties": False,
                "required": ["kind", "evidence"],
                "properties": {
                    "kind": {"enum": ["move_point", "set_value", "change_value", "undo"]},
                    "point": _ID,
                    "code": _ID,
                    "direction": {"enum": ["left", "right", "up", "down", "out", "in", "longer", "shorter"]},
                    "increase": {"type": "boolean"},
                    "amount": {"type": "number", "exclusiveMinimum": 0, "maximum": 100000},
                    "unit": {"enum": ["mm", "cm", "in"]},
                    "evidence": {"type": "string", "maxLength": 300},
                },
            },
        },
        "questions": {"type": "array", "maxItems": 6, "items": {"type": "string", "maxLength": 300}},
    },
}

_OPPOSITE = {"left": "right", "right": "left", "up": "down", "down": "up"}
_VEC = {"left": (-1.0, 0.0), "right": (1.0, 0.0), "up": (0.0, 1.0), "down": (0.0, -1.0)}


@dataclass
class PatternEditOutcome:
    status: str  # "proposed" | "needs_information" | "rejected"
    proposals: list[dict[str, Any]] = field(default_factory=list)
    questions: list[str] = field(default_factory=list)
    issues: list[str] = field(default_factory=list)
    record: GatewayRecord | None = None


def _num_in(text: str, amount: float) -> bool:
    for m in re.finditer(r"\d+(?:\.\d+)?", text):
        if abs(float(m.group(0)) - amount) < 1e-9:
            return True
    return False


def _fmt_cm(mm: float) -> str:
    return f"{mm / 10:g} cm"


def propose_pattern_edits(
    gateway: Gateway,
    *,
    tenant_id: uuid.UUID,
    policy: TenantAiPolicy,
    text: str,
    draft: GarmentDraft,
    current_mm: dict[str, float],
) -> PatternEditOutcome:
    """Read one chat instruction into edit proposals for ``draft`` (nothing is applied)."""
    if len(text) > MAX_TEXT_CHARS:
        return PatternEditOutcome("rejected", issues=[f"Messages are limited to {MAX_TEXT_CHARS} characters."])
    points = {p.point: p for p in draft.points}
    fields = {f.code: f for f in (*draft.measurements, *draft.parameters)}
    payload: dict[str, Any] = {
        "allowed_points": [{"point": p.point, "label": p.label} for p in draft.points],
        "allowed_values": [{"code": f.code, "label": f.label} for f in fields.values()],
        "length_value": draft.length_measurement,
        "allowed_units": sorted(UNIT_TO_MM),
        "untrusted_evidence": {"text": text},
    }

    def domain_check(value: Any) -> tuple[list[str], bool]:
        errs: list[str] = []
        for i, e in enumerate(value["edits"]):
            k = e["kind"]
            if k == "move_point":
                if e.get("point") not in points:
                    errs.append(f"edits/{i}/point: not an allowed point")
                if "direction" not in e or "amount" not in e:
                    errs.append(f"edits/{i}: move_point needs direction and amount")
            elif k in ("set_value", "change_value"):
                if e.get("code") not in fields:
                    errs.append(f"edits/{i}/code: not an allowed value")
                if "amount" not in e:
                    errs.append(f"edits/{i}: {k} needs an amount")
                if k == "change_value" and "increase" not in e:
                    errs.append(f"edits/{i}: change_value needs increase")
            if "amount" in e and not _num_in(text, e["amount"]):
                errs.append(f"edits/{i}/amount: must be a number written in the text")
        return errs, bool(value["questions"])

    res = gateway.run(
        tenant_id=tenant_id,
        policy=policy,
        template=PATTERN_EDIT,
        output_schema=PATTERN_EDIT_V1,
        payload=payload,
        data_classes=("pattern_edit_text",),
        domain_check=domain_check,
    )
    if res.output is None:
        return PatternEditOutcome(
            "rejected",
            issues=[f"The assistant could not read the instruction ({res.record.reason})."],
            record=res.record,
        )
    out = res.output
    proposals: list[dict[str, Any]] = []
    questions: list[str] = list(out["questions"])
    issues: list[str] = []
    for e in out["edits"]:
        kind = e["kind"]
        evidence = e["evidence"][:300]
        if kind == "undo":
            proposals.append({"kind": "undo", "summary": "Undo the last edit", "evidence": evidence})
            continue
        unit = e.get("unit", "cm")
        mm = round(e["amount"] * UNIT_TO_MM[unit], 6)
        if kind == "move_point":
            p = points[e["point"]]
            d = e["direction"]
            axis = (
                p.out
                if d == "out"
                else _OPPOSITE[p.out]
                if d == "in"
                else "down"
                if d == "longer"
                else "up"
                if d == "shorter"
                else d
            )
            if mm > MAX_MOVE_MM:
                issues.append(f"Moving {p.label} by {_fmt_cm(mm)} is more than {_fmt_cm(MAX_MOVE_MM)}; not proposed.")
                continue
            vx, vy = _VEC[axis]
            proposals.append(
                {
                    "kind": "move_point",
                    "point": p.point,
                    "label": p.label,
                    "dx_mm": round(vx * mm, 6) + 0.0,
                    "dy_mm": round(vy * mm, 6) + 0.0,
                    "summary": f"Move {p.label} {_fmt_cm(mm)} {d if d in ('out', 'in') else axis}",
                    "evidence": evidence,
                }
            )
            continue
        f = fields[e["code"]]
        if kind == "change_value":
            cur = current_mm.get(f.code)
            if cur is None:
                questions.append(f"What is the current {f.label}? It is needed to change it by {_fmt_cm(mm)}.")
                continue
            new = round(cur + (mm if e["increase"] else -mm), 6)
        else:
            new = mm
        if new <= 0:
            issues.append(f"{f.label} would become {_fmt_cm(new)}; not proposed.")
            continue
        if f.range_mm is not None and not (f.range_mm[0] <= new <= f.range_mm[1]):
            issues.append(
                f"{f.label} {_fmt_cm(new)} is outside this draft's range "
                f"({_fmt_cm(f.range_mm[0])}–{_fmt_cm(f.range_mm[1])}); not proposed."
            )
            continue
        proposals.append(
            {
                "kind": "set_value",
                "code": f.code,
                "label": f.label,
                "value_mm": new,
                "summary": f"Set {f.label} to {_fmt_cm(new)}",
                "evidence": evidence,
            }
        )
    if not proposals and not questions:
        examples = []
        if draft.points:
            examples.append(f"'let out the {draft.points[0].label.lower()} 1 cm'")
        if draft.measurements:
            examples.append(f"'make the {draft.measurements[0].label.lower()} 70 cm'")
        if draft.length_measurement:
            examples.append("'lengthen by 2 cm'")
        questions.append(
            "I could not find an edit in that. Try " + " or ".join(examples) + ", or drag a point on the pattern."
        )
    status = "proposed" if proposals else "needs_information"
    return PatternEditOutcome(status, proposals[:MAX_EDITS], questions, issues, res.record)


# ------------------------------------------------------------------ mock model

_UNIT = r"(mm|cm|in(?:ch(?:es)?)?\b|\")?"
_AMOUNT = r"(\d+(?:\.\d+)?)\s*" + _UNIT
_DIR_WORDS = {
    "left": "left",
    "right": "right",
    "up": "up",
    "upwards": "up",
    "higher": "up",
    "down": "down",
    "downwards": "down",
    "lower": "down",
    "out": "out",
    "outwards": "out",
    "in": "in",
    "inwards": "in",
    "longer": "longer",
    "shorter": "shorter",
}
_VERB_DIR = [
    (r"\blet\s+out\b|\bwiden\b|\bwider\b|\bloosen\b", "out"),
    (r"\btake\s+in\b|\bnarrow\b|\bnarrower\b|\btighten\b", "in"),
    (r"\blengthen\b|\bextend\b|\bdrop\b", "longer"),
    (r"\bshorten\b", "shorter"),
    (r"\braise\b", "up"),
    (r"\blower\b", "down"),
]


def _unit(u: str | None) -> str:
    if not u:
        return "cm"
    return "in" if u.startswith("in") or u == '"' else u


def _names(label: str, code: str) -> list[str]:
    return sorted({label.lower(), code.replace("_", " ").lower()}, key=len, reverse=True)


_VERBS = "make|set|let|take|move|widen|narrow|lengthen|shorten|raise|lower|increase|decrease|add|reduce|undo"
# Sentence-like clauses; a "." inside a number (0.5) is not a break.
_CLAUSES = re.compile(
    r"(?<!\d)\.|\.(?!\d)|[;\n]|\band then\b|\bthen\b|,\s*and\b|\band\b(?=\s+(?:" + _VERBS + r"))",
    re.I,
)


def pattern_edit_handler(req: ProviderRequest) -> dict[str, Any]:
    """Deterministic stand-in: literal phrases over the allow-lists (see module docstring)."""
    text: str = req.payload["untrusted_evidence"]["text"]
    pts = req.payload["allowed_points"]
    vals = req.payload["allowed_values"]
    length_code = req.payload.get("length_value")
    edits: list[dict[str, Any]] = []
    for clause in _CLAUSES.split(text):
        c = clause.strip()
        low = c.lower()
        if not low:
            continue
        if re.search(r"\bundo\b", low):
            edits.append({"kind": "undo", "evidence": c[:300]})
            continue
        # Values: "make the waist 70 cm", "waist to 70 cm", "increase full length by 2 cm".
        done = False
        for v in sorted(vals, key=lambda x: -len(x["label"])):
            for name in _names(v["label"], v["code"]):
                n = re.escape(name)
                m = re.search(
                    r"\b(increase|add\s+to|add|decrease|reduce|subtract\s+from|subtract)\b.*?\b"
                    + n
                    + r"\b.*?\bby\s+"
                    + _AMOUNT,
                    low,
                )
                if not m:
                    m2 = re.search(
                        r"\b(add|increase|decrease|reduce|subtract)\s+"
                        + _AMOUNT
                        + r"\s+(?:to|from|on)?\s*(?:the\s+)?"
                        + n
                        + r"\b",
                        low,
                    )
                    if m2:
                        edits.append(
                            {
                                "kind": "change_value",
                                "code": v["code"],
                                "increase": m2.group(1) in ("add", "increase"),
                                "amount": float(m2.group(2)),
                                "unit": _unit(m2.group(3)),
                                "evidence": c[:300],
                            }
                        )
                        done = True
                        break
                if m:
                    edits.append(
                        {
                            "kind": "change_value",
                            "code": v["code"],
                            "increase": m.group(1).startswith(("increase", "add")),
                            "amount": float(m.group(2)),
                            "unit": _unit(m.group(3)),
                            "evidence": c[:300],
                        }
                    )
                    done = True
                    break
                m = re.search(r"\b" + n + r"\b\s*(?:to|=|:|is|should be|of)?\s*" + _AMOUNT, low)
                if m and re.search(r"\b(make|set|change|use|want|should|to|=|:)\b|=|:", low):
                    edits.append(
                        {
                            "kind": "set_value",
                            "code": v["code"],
                            "amount": float(m.group(1)),
                            "unit": _unit(m.group(2)),
                            "evidence": c[:300],
                        }
                    )
                    done = True
                    break
            if done:
                break
        if done:
            continue
        # Point moves: a labelled point, an amount and a direction (word or verb).
        amt = re.search(_AMOUNT, low)
        point = None
        for p in sorted(pts, key=lambda x: -len(x["label"])):
            if any(re.search(r"\b" + re.escape(nm) + r"\b", low) for nm in _names(p["label"], p["point"])):
                point = p
                break
        direction = None
        for w in re.findall(r"[a-z]+", low):
            if w in _DIR_WORDS and not (w == "in" and re.search(r"\btake\s+in\b", low)):
                direction = _DIR_WORDS[w]
        if direction is None or (direction == "in" and re.search(r"\b\d+(?:\.\d+)?\s*in\b", low)):
            direction = next((d for pat, d in _VERB_DIR if re.search(pat, low)), direction)
        if point and amt and direction:
            edits.append(
                {
                    "kind": "move_point",
                    "point": point["point"],
                    "direction": direction,
                    "amount": float(amt.group(1)),
                    "unit": _unit(amt.group(2)),
                    "evidence": c[:300],
                }
            )
            continue
        # Whole-garment length: "lengthen by 2 cm", "make it 3 cm shorter".
        if length_code and amt and direction in ("longer", "shorter"):
            edits.append(
                {
                    "kind": "change_value",
                    "code": length_code,
                    "increase": direction == "longer",
                    "amount": float(amt.group(1)),
                    "unit": _unit(amt.group(2)),
                    "evidence": c[:300],
                }
            )
    return {"edits": edits[:MAX_EDITS], "questions": []}
