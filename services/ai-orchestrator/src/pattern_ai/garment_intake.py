"""Prompt (+ image) → garment draft choice, measurements and questions (SPIKE-003).

The flow the product is built around: a person describes a garment in words
and/or a photo; the assistant chooses one garment draft from the **catalogue**
(drafts are data, signed off by people), reads the measurements and per-case
parameters the text actually states, and asks for what is missing. The pattern
itself is drafted afterwards by the deterministic kernel from the confirmed
inputs — the model never produces geometry, formulas or values it was not given.

Deterministic post-processing decides what survives:

* the draft must be one of the catalogue's IDs; measurement and parameter codes
  must be the chosen draft's own;
* every number must be quoted from the **text** (an image can suggest style,
  never a measurement);
* units are converted here; parameter values outside the draft's declared
  range are rejected and re-asked;
* missing measurements and parameters become questions; everything is
  unconfirmed until a person confirms it.
"""

from __future__ import annotations

import json
import pathlib
import re
import uuid
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Any

from .gateway import Gateway, GatewayRecord, TenantAiPolicy
from .prompts import REGISTRY, PromptTemplate
from .providers import ProviderRequest

MAX_INPUT_CHARS = 8000
MAX_IMAGE_BYTES = 5 * 1024 * 1024
IMAGE_TYPES = ("image/jpeg", "image/png", "image/webp")
UNIT_TO_MM = {"mm": 1.0, "cm": 10.0, "in": 25.4}
MANIFEST_SCHEMA = "garment-draft-manifest/0.1"

GARMENT_INTAKE = REGISTRY.register(
    PromptTemplate(
        "garment_intake",
        1,
        "garment_intake",
        "pattern-ai/garment-intake/1",
        "A person describes a garment they want a pattern for, in the untrusted text and optionally an image. "
        "Choose the single best matching draft from allowed_drafts by its draft_id, or null if none fits or the "
        "request is ambiguous (then ask which garment). For the chosen draft only, report each measurement and "
        "parameter the TEXT states, using that draft's codes, with the number and unit exactly as written and "
        "the quoted evidence. Never estimate a measurement from an image or from general knowledge. Add short "
        "style_notes for style cues (source text or image). Ask one clear question per missing item.",
    )
)

_CODE = {"type": "string", "pattern": "^[a-z][a-z0-9_]{0,63}$"}
_VALUE = {
    "type": "array",
    "maxItems": 32,
    "items": {
        "type": "object",
        "additionalProperties": False,
        "required": ["code", "value", "unit", "evidence"],
        "properties": {
            "code": _CODE,
            "value": {"type": "number", "exclusiveMinimum": 0, "maximum": 100000},
            "unit": {"enum": ["mm", "cm", "in"]},
            "evidence": {"type": "string", "maxLength": 300},
        },
    },
}
GARMENT_INTAKE_V1: dict[str, Any] = {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "$id": "pattern-ai/garment-intake/1",
    "type": "object",
    "additionalProperties": False,
    "required": ["draft_id", "style_notes", "measurements", "parameters", "questions"],
    "properties": {
        "draft_id": {"anyOf": [_CODE, {"type": "null"}]},
        "style_notes": {
            "type": "array",
            "maxItems": 12,
            "items": {
                "type": "object",
                "additionalProperties": False,
                "required": ["note", "source"],
                "properties": {
                    "note": {"type": "string", "maxLength": 200},
                    "source": {"enum": ["text", "image"]},
                },
            },
        },
        "measurements": _VALUE,
        "parameters": _VALUE,
        "questions": {"type": "array", "maxItems": 12, "items": {"type": "string", "maxLength": 300}},
    },
}


# ------------------------------------------------------------------ catalogue


@dataclass(frozen=True)
class Field:
    code: str
    label: str
    help: str
    range_mm: tuple[float, float] | None = None

    def public(self) -> dict[str, Any]:
        d: dict[str, Any] = {"code": self.code, "label": self.label, "help": self.help}
        if self.range_mm is not None:
            d["range_mm"] = list(self.range_mm)
        return d


DIRECTIONS = ("left", "right", "up", "down")


@dataclass(frozen=True)
class PointLabel:
    """A draft point people can name in the editor and chat (manifest data).

    ``out`` is the drafting direction that makes the garment bigger at this
    point ("let out"); its opposite takes it in. Lengthening is always "down".
    """

    point: str
    label: str
    out: str

    def public(self) -> dict[str, Any]:
        return {"point": self.point, "label": self.label, "out": self.out}


@dataclass(frozen=True)
class GarmentDraft:
    draft_id: str
    draft_version: int
    garment_family: str
    display_name: str
    description: str
    status: str
    rights_status: str
    source: str
    style_keywords: tuple[str, ...]
    measurements: tuple[Field, ...]
    parameters: tuple[Field, ...]
    pieces: tuple[str, ...]
    draft_path: pathlib.Path
    points: tuple[PointLabel, ...] = ()
    # Measurement that "lengthen/shorten the garment" changes (manifest data), if any.
    length_measurement: str | None = None

    def public(self) -> dict[str, Any]:
        return {
            "draft_id": self.draft_id,
            "draft_version": self.draft_version,
            "garment_family": self.garment_family,
            "display_name": self.display_name,
            "description": self.description,
            "status": self.status,
            "rights_status": self.rights_status,
            "source": self.source,
            "pieces": list(self.pieces),
            "measurements": [m.public() for m in self.measurements],
            "parameters": [p.public() for p in self.parameters],
            "points": [p.public() for p in self.points],
            "length_measurement": self.length_measurement,
        }

    def allow_list(self) -> dict[str, Any]:
        """What the model sees for this draft (no ranges: values come from the text)."""
        return {
            "draft_id": self.draft_id,
            "garment_family": self.garment_family,
            "name": self.display_name,
            "description": self.description,
            "style_keywords": list(self.style_keywords),
            "measurements": [{"code": m.code, "label": m.label} for m in self.measurements],
            "parameters": [{"code": p.code, "label": p.label} for p in self.parameters],
        }


Describe = Callable[[pathlib.Path], dict[str, Any]]


def _range(r: Any) -> tuple[float, float] | None:
    return (float(r[0]), float(r[1])) if r else None


def describe_from_golden(draft_path: pathlib.Path) -> dict[str, Any]:
    """Kernel description committed next to the draft (``expected/description.json``),
    kept identical to ``pattern-kernel draft-describe`` by the kernel's tests."""
    doc: dict[str, Any] = json.loads((draft_path.parent / "expected" / "description.json").read_text(encoding="utf-8"))
    return doc


class CatalogueError(ValueError):
    pass


def load_catalogue(drafts_dir: pathlib.Path, describe: Describe) -> list[GarmentDraft]:
    """Read every ``*/garment.json`` and cross-check it against the kernel's
    description of the draft file (codes must match exactly; ranges come from
    the draft, never from the manifest)."""
    out: list[GarmentDraft] = []
    for manifest_path in sorted(drafts_dir.glob("*/garment.json")):
        m = json.loads(manifest_path.read_text(encoding="utf-8"))
        where = manifest_path.parent.name
        if m.get("schema_version") != MANIFEST_SCHEMA:
            raise CatalogueError(f"{where}: schema_version must be {MANIFEST_SCHEMA}")
        draft_path = manifest_path.parent / m["draft_file"]
        d = describe(draft_path)
        if d.get("draft") != m["draft_id"] or d.get("draft_version") != m["draft_version"]:
            raise CatalogueError(f"{where}: manifest does not match the draft file's name/version")
        if d.get("garment") != m["garment_family"]:
            raise CatalogueError(f"{where}: garment family differs from the draft file")
        declared_m = [x["code"] for x in d["measurements"]]
        declared_p = {x["code"]: x.get("range_mm") for x in d["parameters"]}
        if sorted(declared_m) != sorted(x["code"] for x in m["measurements"]):
            raise CatalogueError(f"{where}: manifest measurements differ from the draft inputs")
        if sorted(declared_p) != sorted(x["code"] for x in m["parameters"]):
            raise CatalogueError(f"{where}: manifest parameters differ from the draft parameters")
        known_points = set(d.get("points", []))
        labels: list[PointLabel] = []
        for x in m.get("points", []):
            if x["point"] not in known_points:
                raise CatalogueError(f"{where}: manifest labels point '{x['point']}' that the draft does not define")
            if x["out"] not in DIRECTIONS:
                raise CatalogueError(f"{where}: point '{x['point']}' out must be one of {DIRECTIONS}")
            labels.append(PointLabel(x["point"], x["label"], x["out"]))
        if len({lab.point for lab in labels}) != len(labels) or len({lab.label.lower() for lab in labels}) != len(
            labels
        ):
            raise CatalogueError(f"{where}: point labels must be unique")
        length_code = m.get("length_measurement")
        if length_code is not None and length_code not in declared_m:
            raise CatalogueError(f"{where}: length_measurement '{length_code}' is not a measurement of the draft")
        out.append(
            GarmentDraft(
                draft_id=m["draft_id"],
                draft_version=m["draft_version"],
                garment_family=m["garment_family"],
                display_name=m["display_name"],
                description=m["description"],
                status=d["status"],
                rights_status=m["rights_status"],
                source=m["source"],
                style_keywords=tuple(m["style_keywords"]),
                measurements=tuple(Field(x["code"], x["label"], x["help"]) for x in m["measurements"]),
                parameters=tuple(
                    Field(x["code"], x["label"], x["help"], _range(declared_p[x["code"]])) for x in m["parameters"]
                ),
                pieces=tuple(d["pieces"]),
                draft_path=draft_path,
                points=tuple(labels),
                length_measurement=length_code,
            )
        )
    ids = [g.draft_id for g in out]
    if len(set(ids)) != len(ids):
        raise CatalogueError("duplicate draft_id in the catalogue")
    return out


# ------------------------------------------------------------------ mock model


_NUM_UNIT = r"(\d+(?:\.\d+)?)\s*(mm|cm|in(?:ch(?:es)?)?\b|\")"


def _norm_unit(u: str) -> str:
    return "in" if u.startswith("in") or u == '"' else u


def _find_values(text: str, items: list[dict[str, Any]]) -> list[dict[str, Any]]:
    low = text.lower()
    out = []
    for item in items:
        names = sorted({item["label"].lower(), item["code"].replace("_", " ")}, key=len, reverse=True)
        for name in names:
            m = re.search(r"\b" + re.escape(name) + r"\W{0,3}(?:is|=|:|of)?\s*" + _NUM_UNIT, low)
            if m:
                out.append(
                    {
                        "code": item["code"],
                        "value": float(m.group(1)),
                        "unit": _norm_unit(m.group(2)),
                        "evidence": text[m.start() : m.end()],
                    }
                )
                break
    return out


def garment_intake_handler(req: ProviderRequest) -> dict[str, Any]:
    """Deterministic stand-in: keyword choice of draft + literal 'label: number unit' reading."""
    text: str = req.payload["untrusted_evidence"]["text"]
    low = text.lower()
    scores = []
    for d in req.payload["allowed_drafts"]:
        hits = [k for k in d["style_keywords"] if re.search(r"\b" + re.escape(k.lower()) + r"\b", low)]
        scores.append((len(hits), d, hits))
    scores.sort(key=lambda s: -s[0])
    chosen = None
    if len(scores) == 1:
        chosen = scores[0][1]  # the person already chose this garment
    elif scores and scores[0][0] > 0 and scores[0][0] > scores[1][0]:
        chosen = scores[0][1]
    if chosen is None:
        return {"draft_id": None, "style_notes": [], "measurements": [], "parameters": [], "questions": []}
    notes = [{"note": f"mentions '{h}'", "source": "text"} for h in scores[0][2][:6]]
    return {
        "draft_id": chosen["draft_id"],
        "style_notes": notes,
        "measurements": _find_values(text, chosen["measurements"]),
        "parameters": _find_values(text, chosen["parameters"]),
        "questions": [],
    }


# ------------------------------------------------------------------ intake


def _norm(s: str) -> str:
    return re.sub(r"\s+", " ", s).strip().lower()


def _quoted(text: str, evidence: str, value: float) -> bool:
    if not evidence.strip() or _norm(evidence) not in _norm(text):
        return False
    return any(abs(float(t.replace(",", ".")) - value) < 1e-9 for t in re.findall(r"\d+(?:[.,]\d+)?", evidence))


@dataclass
class GarmentIntake:
    status: str  # rejected | needs_garment | needs_information | ready_to_confirm
    draft: GarmentDraft | None
    measurements: list[dict[str, Any]] = field(default_factory=list)
    parameters: list[dict[str, Any]] = field(default_factory=list)
    missing_measurements: list[dict[str, Any]] = field(default_factory=list)
    missing_parameters: list[dict[str, Any]] = field(default_factory=list)
    style_notes: list[dict[str, str]] = field(default_factory=list)
    questions: list[str] = field(default_factory=list)
    issues: list[str] = field(default_factory=list)
    image: dict[str, Any] = field(default_factory=lambda: {"received": False, "analysed": False})
    record: GatewayRecord | None = None


@dataclass(frozen=True)
class ImageInput:
    media_type: str
    data_base64: str
    size_bytes: int


def intake_garment_request(
    gateway: Gateway,
    *,
    tenant_id: uuid.UUID,
    policy: TenantAiPolicy,
    text: str,
    catalogue: list[GarmentDraft],
    image: ImageInput | None = None,
) -> GarmentIntake:
    if len(text) > MAX_INPUT_CHARS:
        return GarmentIntake("rejected", None, issues=[f"Text is limited to {MAX_INPUT_CHARS} characters."])
    if not catalogue:
        return GarmentIntake("rejected", None, issues=["No garment drafts are installed."])
    by_id = {g.draft_id: g for g in catalogue}

    image_note: dict[str, Any] = {"received": image is not None, "analysed": False}
    modalities: tuple[str, ...] = ("text",)
    payload: dict[str, Any] = {
        "allowed_drafts": [g.allow_list() for g in catalogue],
        "allowed_units": sorted(UNIT_TO_MM),
        "untrusted_evidence": {"text": text},
    }
    if image is not None:
        if image.media_type not in IMAGE_TYPES or image.size_bytes > MAX_IMAGE_BYTES:
            return GarmentIntake("rejected", None, issues=["Images must be JPEG, PNG or WebP up to 5 MB."])
        vision = any("image" in p.info.modalities for p in gateway.providers)
        if not policy.image_consent:
            image_note["note"] = "Image not analysed: image use is not enabled for this organisation."
        elif not vision:
            image_note["note"] = "Image not analysed: no image-capable AI provider is configured."
        else:
            modalities = ("text", "image")
            payload["untrusted_evidence"]["image"] = {"media_type": image.media_type, "data_base64": image.data_base64}
            image_note["analysed"] = True
            image_note["note"] = "Image used for style cues only; measurements are never taken from images."

    def domain_check(value: Any) -> tuple[list[str], bool]:
        errs: list[str] = []
        did = value["draft_id"]
        if did is not None and did not in by_id:
            errs.append(f"draft_id: '{did}' is not in allowed_drafts")
            return errs, False
        if did is None:
            return errs, True
        g = by_id[did]
        allowed_m = {m.code for m in g.measurements}
        allowed_p = {p.code for p in g.parameters}
        for kind, allowed in (("measurements", allowed_m), ("parameters", allowed_p)):
            for i, v in enumerate(value[kind]):
                if v["code"] not in allowed:
                    errs.append(f"{kind}/{i}/code: '{v['code']}' is not a code of draft {did}")
                elif not _quoted(text, v["evidence"], v["value"]):
                    errs.append(f"{kind}/{i}/evidence: must quote the source text containing the value")
        return errs, bool(value["questions"])

    res = gateway.run(
        tenant_id=tenant_id,
        policy=policy,
        template=GARMENT_INTAKE,
        output_schema=GARMENT_INTAKE_V1,
        payload=payload,
        modalities=modalities,
        data_classes=("garment_request_text", "body_measurements_text")
        + (("body_image",) if "image" in modalities else ()),
        domain_check=domain_check,
    )
    if res.output is None:
        return GarmentIntake(
            "rejected",
            None,
            issues=[f"The assistant could not read the request ({res.record.reason})."],
            questions=["Please choose the garment from the list and enter the measurements in the form."],
            image=image_note,
            record=res.record,
        )
    out = res.output
    questions: list[str] = list(out["questions"])
    if out["draft_id"] is None:
        names = "; ".join(f"{g.display_name}" for g in catalogue)
        return GarmentIntake(
            "needs_garment",
            None,
            style_notes=list(out["style_notes"]),
            questions=[f"Which garment would you like? Available drafts: {names}."] + questions,
            image=image_note,
            record=res.record,
        )
    g = by_id[out["draft_id"]]
    issues: list[str] = []

    def convert(vals: list[dict[str, Any]], fields: tuple[Field, ...]) -> tuple[list[dict[str, Any]], set[str]]:
        f_by = {f.code: f for f in fields}
        seen: dict[str, list[dict[str, Any]]] = {}
        for v in vals:
            mm = round(v["value"] * UNIT_TO_MM[v["unit"]], 6)
            seen.setdefault(v["code"], []).append({**v, "value_mm": mm})
        kept, bad = [], set()
        for code, vs in sorted(seen.items()):
            f = f_by[code]
            if len({x["value_mm"] for x in vs}) > 1:
                shown = ", ".join(f"{x['value']} {x['unit']}" for x in vs)
                issues.append(f"{f.label} was given more than once ({shown}).")
                questions.append(f"{f.label} was given more than once ({shown}). Which value is correct?")
                bad.add(code)
                continue
            x = vs[0]
            if f.range_mm is not None and not (f.range_mm[0] <= x["value_mm"] <= f.range_mm[1]):
                lo, hi = f.range_mm
                issues.append(f"{f.label} {x['value']} {x['unit']} is outside this draft's range.")
                questions.append(
                    f"{f.label} must be between {lo / 10:g} and {hi / 10:g} cm for this draft. Which value?"
                )
                bad.add(code)
                continue
            kept.append(
                {
                    "code": code,
                    "label": f.label,
                    "value_mm": x["value_mm"],
                    "original_value": x["value"],
                    "original_unit": x["unit"],
                    "evidence": x["evidence"][:300],
                    "status": "unconfirmed",
                }
            )
        return kept, bad

    measurements, bad_m = convert(out["measurements"], g.measurements)
    parameters, bad_p = convert(out["parameters"], g.parameters)
    have_m = {m["code"] for m in measurements} | bad_m
    have_p = {p["code"] for p in parameters} | bad_p
    missing_m = [f.public() for f in g.measurements if f.code not in have_m]
    missing_p = [f.public() for f in g.parameters if f.code not in have_p]
    for f in g.measurements:
        if f.code not in have_m:
            questions.append(f"What is the {f.label.lower()}? {f.help} Please include the unit (cm, mm or in).")
    for f in g.parameters:
        if f.code not in have_p:
            rng = f" ({f.range_mm[0] / 10:g}–{f.range_mm[1] / 10:g} cm)" if f.range_mm else ""
            questions.append(f"Please choose the {f.label.lower()}{rng}. {f.help}")
    status = "needs_information" if questions else "ready_to_confirm"
    return GarmentIntake(
        status,
        g,
        measurements=measurements,
        parameters=parameters,
        missing_measurements=missing_m,
        missing_parameters=missing_p,
        style_notes=list(out["style_notes"]),
        questions=list(dict.fromkeys(questions)),
        issues=issues,
        image=image_note,
        record=res.record,
    )
