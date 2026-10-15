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

from .builder import OPTIONS as DESIGN_OPTIONS
from .builder import BuildError, Design, build, feature_count, read_design
from .compose import PARTS, ComposeError, Composition, PartOffer, compose
from .gateway import Gateway, GatewayRecord, TenantAiPolicy
from .prompts import REGISTRY, PromptTemplate
from .providers import ProviderRequest

MAX_INPUT_CHARS = 8000
MAX_IMAGE_BYTES = 5 * 1024 * 1024
IMAGE_TYPES = ("image/jpeg", "image/png", "image/webp")
UNIT_TO_MM = {"mm": 1.0, "cm": 10.0, "in": 25.4}
# Half shoulder widths in the book run about 12 to 22 cm; more is most likely the full width.
MAX_HALF_SHOULDER_MM = 250.0
MANIFEST_SCHEMA = "garment-draft-manifest/0.1"

GARMENT_INTAKE = REGISTRY.register(
    PromptTemplate(
        "garment_intake",
        2,
        "garment_intake",
        "pattern-ai/garment-intake/2",
        "A person describes a garment they want a pattern for, in the untrusted text and optionally an image. "
        "Choose the single best matching draft from allowed_drafts by its draft_id, or null if none fits or the "
        "request is ambiguous (then ask which garment). If the garment is a variety or a combination of catalogue "
        "drafts, also give a composition: the base draft_id, swaps of parts (sleeve, collar) taken from another "
        "draft that lists that part under its parts, and/or further drafts made together with it (an outfit). "
        "If the person describes a NEW design that no draft or mix covers (a dress or top defined by its "
        "features), set draft_id null and give design instead: kind and the listed feature values only. "
        "Only use draft_ids and parts listed in allowed_drafts; never invent a draft or a part. For the chosen "
        "draft(s) only, report each measurement and parameter the TEXT states, using that draft's codes (and the "
        "draft_id it belongs to as garment when it is not the base), with the number and unit exactly as written "
        "and the quoted evidence. Never estimate a measurement from an image or from general knowledge. Add short "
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
            # Composite garments: the draft the code belongs to (default: the base).
            "garment": _CODE,
        },
    },
}
_COMPOSITION = {
    "type": "object",
    "additionalProperties": False,
    "required": ["base", "swaps", "with"],
    "properties": {
        "base": _CODE,
        "swaps": {
            "type": "array",
            "maxItems": 3,
            "items": {
                "type": "object",
                "additionalProperties": False,
                "required": ["part", "from"],
                "properties": {"part": {"enum": list(PARTS)}, "from": _CODE},
            },
        },
        "with": {"type": "array", "maxItems": 2, "items": _CODE},
    },
}
_DESIGN = {
    "type": "object",
    "additionalProperties": False,
    "required": ["kind"],
    "properties": {k: {"enum": list(v)} for k, v in DESIGN_OPTIONS.items()},
}
GARMENT_INTAKE_V2: dict[str, Any] = {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "$id": "pattern-ai/garment-intake/2",
    "type": "object",
    "additionalProperties": False,
    "required": ["draft_id", "style_notes", "measurements", "parameters", "questions"],
    "properties": {
        "draft_id": {"anyOf": [_CODE, {"type": "null"}]},
        "composition": {"anyOf": [_COMPOSITION, {"type": "null"}]},
        "design": {"anyOf": [_DESIGN, {"type": "null"}]},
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
    # Parts this draft can lend to mixed garments (manifest data, SPIKE-013).
    parts: tuple[PartOffer, ...] = ()
    # Parts drafted into the body that cannot be swapped or added (a kimono sleeve).
    built_in: tuple[str, ...] = ()
    # The book example inputs (shown as examples, never used as a person's values).
    example: dict[str, dict[str, float]] = field(default_factory=dict)
    # Composite drafts only: the composed draft text, what it was mixed from, the
    # joins to check, and which component input/parameter each code came from.
    draft_text: str | None = None
    mixed_from: tuple[str, ...] = ()
    checks: tuple[str, ...] = ()
    field_map: tuple[tuple[tuple[str, str], str], ...] = ()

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
            "example": {k: dict(v) for k, v in self.example.items()},
            "mixed_from": list(self.mixed_from),
            "checks": list(self.checks),
        }

    def allow_list(self) -> dict[str, Any]:
        """What the model sees for this draft (no ranges: values come from the text)."""
        return {
            "draft_id": self.draft_id,
            "garment_family": self.garment_family,
            "name": self.display_name,
            "description": self.description,
            "style_keywords": list(self.style_keywords),
            "pieces": list(self.pieces),
            "measurements": [{"code": m.code, "label": m.label} for m in self.measurements],
            "parameters": [{"code": p.code, "label": p.label} for p in self.parameters],
            "parts": [o.public() for o in self.parts],
            "built_in": list(self.built_in),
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
        offers: list[PartOffer] = []
        for x in m.get("parts", []):
            if x["part"] not in PARTS:
                raise CatalogueError(f"{where}: part '{x['part']}' must be one of {PARTS}")
            if not x["pieces"] or any(pc not in d["pieces"] for pc in x["pieces"]):
                raise CatalogueError(f"{where}: part '{x['part']}' names pieces the draft does not have")
            offers.append(
                PartOffer(
                    x["part"], x["style"], x["label"], tuple(x["pieces"]), tuple(k.lower() for k in x["keywords"])
                )
            )
        if len({o.part for o in offers}) != len(offers):
            raise CatalogueError(f"{where}: each part may be offered once")
        built_in = tuple(m.get("built_in", []))
        if any(b not in PARTS or b in {o.part for o in offers} for b in built_in):
            raise CatalogueError(f"{where}: built_in parts must be parts ({PARTS}) that are not offered")
        example: dict[str, dict[str, float]] = {}
        if m.get("example_inputs"):
            ex = json.loads((manifest_path.parent / m["example_inputs"]).read_text(encoding="utf-8"))
            example = {
                "measurements_mm": {k: float(v) for k, v in ex.get("measurements_mm", {}).items()},
                "params_mm": {k: float(v) for k, v in ex.get("params_mm", {}).items()},
            }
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
                parts=tuple(offers),
                built_in=built_in,
                example=example,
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


# Other words people use for a measurement (the stand-in reads these too; a real model
# knows them). "length" alone means the full length unless another length is named.
_ALSO = {
    "chest": ["bust"],
    "seat": ["hip round", "hips", "hip"],
    "full_length": ["garment length", "total length", "length"],
    "bottom": ["bottom round", "hem round"],
}
_OTHER_LENGTH = r"(?<!sleeve )(?<!sleeve-)(?<!waist )(?<!leg )(?<!bodice )(?<!front )(?<!inside )"


def _find_values(text: str, items: list[dict[str, Any]]) -> list[dict[str, Any]]:
    low = text.lower()
    out = []
    for item in items:
        names = sorted({item["label"].lower(), item["code"].replace("_", " ")}, key=len, reverse=True)
        names += _ALSO.get(item["code"], [])
        for name in names:
            guard = _OTHER_LENGTH if name == "length" else ""
            m = re.search(guard + r"\b" + re.escape(name) + r"\W{0,3}(?:is|=|:|of)?\s*" + _NUM_UNIT, low)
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


# What a person says not to make ("not a kalidar kurta", "do not add flared panels")
# is taken out before garments and parts are matched.
_NEGATED = re.compile(r"\b(?:not|no|without|never|don't|do not|instead of|rather than|avoid)\b[^.;,\n]*")


def _strip_negated(low: str) -> str:
    return _NEGATED.sub(lambda m: " " * len(m.group(0)), low)


# Families listed first are the "top" of an outfit (the base of the mix).
_TOP_FAMILIES = ("blouse", "kameez", "shirt", "kurta", "frock", "dress", "coat")
# Asking for sleeves without naming a kind adds the plain sleeve to a sleeveless garment.
_GENERIC_SLEEVE = re.compile(r"\b(with|and|add|plus)\s+(\w+\s+)?sleeves?\b")
_DEFAULT_SLEEVE = "plain_sleeve"
# Outfit names that do not name their garments.
_ALIASES = {
    "punjabi suit": "punjabi kameez and salwar",
    "salwar suit": "kameez and salwar",
    "churidar suit": "kameez and chudidar",
    "chudidar suit": "kameez and chudidar",
}


def _hits(keywords: list[str], low: str) -> list[str]:
    return [k for k in keywords if re.search(r"\b" + re.escape(k.lower()) + r"\b", low)]


def garment_intake_handler(req: ProviderRequest) -> dict[str, Any]:
    """Deterministic stand-in: keyword choice of draft(s) and parts + literal 'label: number unit' reading."""
    text: str = req.payload["untrusted_evidence"]["text"]
    allowed: list[dict[str, Any]] = req.payload["allowed_drafts"]
    by_id = {d["draft_id"]: d for d in allowed}
    low = text.lower()
    for alias, meaning in _ALIASES.items():
        low = re.sub(r"\b" + re.escape(alias) + r"\b", meaning, low)
    nothing: dict[str, Any] = {
        "draft_id": None,
        "composition": None,
        "design": None,
        "style_notes": [],
        "measurements": [],
        "parameters": [],
        "questions": [],
    }
    if len(allowed) == 1:  # the person already chose this garment
        d = allowed[0]
        return {
            **nothing,
            "draft_id": d["draft_id"],
            "measurements": _find_values(text, d["measurements"]),
            "parameters": _find_values(text, d["parameters"]),
        }

    # 0. A new design described by its features (dress / top + collar, sleeve, closure, skirt ...).
    design = read_design(_strip_negated(low))
    intent = bool(re.search(r"\b(create|design|custom|unique|fusion|new|indo[- ]western|combine)\b", low))
    built: dict[str, Any] | None = None
    if design is not None and feature_count(_strip_negated(low)) >= 2:
        g = build(design).allow_list()
        built = {
            **nothing,
            "design": {"kind": design.kind, **{k: getattr(design, k) for k in DESIGN_OPTIONS if k != "kind"}},
            "style_notes": [{"note": "new design: " + design.name(), "source": "text"}],
            "measurements": _find_values(text, g["measurements"]),
            "parameters": _find_values(text, g["parameters"]),
        }

    # 1. Named parts ("full sleeves", "nehru collar") are read first and taken out of the text.
    part_hits: list[tuple[str, str, str]] = []  # (part, style, phrase)
    offers = sorted(
        ((o, d["draft_id"]) for d in allowed for o in d.get("parts", [])),
        key=lambda x: -max((len(k) for k in x[0]["keywords"]), default=0),
    )
    rest = _strip_negated(low)
    for o, _ in offers:
        for k in sorted(o["keywords"], key=len, reverse=True):
            m = re.search(r"\b" + re.escape(k) + r"\b", rest)
            if m and not any(p == o["part"] for p, _, _ in part_hits):
                part_hits.append((o["part"], o["style"], k))
                rest = rest[: m.start()] + " " * len(k) + rest[m.end() :]
    generic_sleeve = not any(p == "sleeve" for p, _, _ in part_hits) and bool(_GENERIC_SLEEVE.search(rest))

    # 2. Garments, best first; each one crosses out the words it used, so a phrase
    #    ("chudidar pyjama", "a-line frock") never counts for two garments.
    def rank(fam: str) -> int:
        return _TOP_FAMILIES.index(fam) if fam in _TOP_FAMILIES else 99

    chosen: list[tuple[dict[str, Any], list[str]]] = []
    while len(chosen) < 3:
        used = {d["garment_family"] for d, _ in chosen}
        top_taken = any(f in _TOP_FAMILIES for f in used)
        scored = []
        for d in allowed:
            # An outfit has one top: a second top's words describe the first.
            if d["garment_family"] in used or (top_taken and d["garment_family"] in _TOP_FAMILIES):
                continue
            h = _hits(d["style_keywords"], rest)
            if h:
                # A keyword inside a longer one that also matched ("frock" in "girls frock") counts once.
                own = [k for k in h if not any(k != o and re.search(r"\b" + re.escape(k) + r"\b", o) for o in h)]
                scored.append((sum(len(re.split(r"[\s-]+", k)) for k in own), d, h))
        if not scored:
            break
        scored.sort(key=lambda x: (-x[0], rank(x[1]["garment_family"])))
        top = scored[0]
        if any(x[0] == top[0] and x[1]["garment_family"] == top[1]["garment_family"] for x in scored[1:]):
            if not chosen:
                return built or nothing  # ambiguous within a family: ask which garment
            break
        chosen.append((top[1], top[2]))
        for k in sorted(top[2], key=len, reverse=True):
            rest = re.sub(r"\b" + re.escape(k.lower()) + r"\b", " " * len(k), rest)
    if not chosen:
        return built or nothing
    # A described new design wins over a loose catalogue match ("create a ... dress with ...").
    longest = max((len(re.split(r"[\s-]+", k)) for _, hs in chosen for k in hs), default=0)
    same_kind = {"dress": {"dress", "frock"}, "top": {"blouse", "shirt", "kameez", "kurta", "top"}}
    if built is not None and intent and design is not None:
        if longest < 3 or not any(d["garment_family"] in same_kind[design.kind] for d, _ in chosen):
            return built
    chosen.sort(key=lambda x: rank(x[0]["garment_family"]))
    base, base_hits = chosen[0]
    # A garment that already has a skirt (a frock) is not paired with another skirt.
    has_skirt = any("skirt" in pc for pc in base.get("pieces", []))
    outfit = [d["draft_id"] for d, _ in chosen[1:3] if not (has_skirt and d["garment_family"] == "skirt")]

    # 3. Parts: swap in when the base lacks the part or has a different kind.
    def base_style(part: str) -> str | None:
        return next((o["style"] for o in base.get("parts", []) if o["part"] == part), None)

    def donor_of(part: str, style: str) -> str | None:
        return next(
            (d for o, d in sorted(offers, key=lambda x: x[1]) if o["part"] == part and o["style"] == style), None
        )

    swaps: list[dict[str, str]] = []

    # A garment that drafts its own part (sleeve, collar, pocket) without offering
    # it as a part keeps it.
    def drafts_own(part: str) -> bool:
        return base_style(part) is None and (
            part in base.get("built_in", []) or any(part in pc for pc in base.get("pieces", []))
        )

    own_sleeve = drafts_own("sleeve")
    for part, style, _ in part_hits:
        if drafts_own(part):
            continue
        if base_style(part) != style:
            donor = donor_of(part, style)
            if donor is not None:
                swaps.append({"part": part, "from": donor})
    if generic_sleeve and base_style("sleeve") is None and not own_sleeve:
        donor = donor_of("sleeve", _DEFAULT_SLEEVE)
        if donor is not None:
            swaps.append({"part": "sleeve", "from": donor})
    notes = [{"note": f"mentions '{h}'", "source": "text"} for h in base_hits[:4]]
    notes += [{"note": f"asks for '{k}'", "source": "text"} for _, _, k in part_hits[:2]]

    # 4. Values: the base's own fields, then the swapped parts' and the other garments' fields.
    measurements = _find_values(text, base["measurements"])
    parameters = _find_values(text, base["parameters"])
    have = {v["code"] for v in measurements}
    for sw in swaps:
        for v in _find_values(text, by_id[sw["from"]]["measurements"]):
            if v["code"] not in have:
                have.add(v["code"])
                measurements.append(v)
    composition = {"base": base["draft_id"], "swaps": swaps, "with": outfit} if (swaps or outfit) else None
    return {
        "draft_id": base["draft_id"],
        "composition": composition,
        "style_notes": notes,
        "measurements": measurements,
        "parameters": parameters,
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

    def target(value: Any) -> GarmentDraft | str:
        """The chosen catalogue draft, the composite or new design it describes, or an error message."""
        if value.get("design") is not None:
            try:
                return build(Design.make(**value["design"]))
            except BuildError as e:
                return f"design: {e}"
        did = value["draft_id"]
        comp = value.get("composition")
        if comp is None:
            return by_id[did]
        c = Composition(
            comp["base"],
            tuple(sorted((s["part"], s["from"]) for s in comp["swaps"])),
            tuple(comp["with"]),
        )
        if c.base != did:
            return "composition/base: must be the chosen draft_id"
        try:
            return compose(c, by_id)
        except ComposeError as e:
            return f"composition: {e}"

    def code_of(g: GarmentDraft, base_id: str, v: dict[str, Any]) -> str | None:
        """Map a value's (garment, code) to the code of the chosen (possibly composite) draft."""
        garment = v.get("garment") or base_id
        fm = dict(g.field_map)
        if (garment, v["code"]) in fm:
            return fm[(garment, v["code"])]
        own = {f.code for f in g.measurements} | {f.code for f in g.parameters}
        return v["code"] if garment == base_id and v["code"] in own else None

    def domain_check(value: Any) -> tuple[list[str], bool]:
        errs: list[str] = []
        did = value["draft_id"]
        if did is not None and did not in by_id:
            errs.append(f"draft_id: '{did}' is not in allowed_drafts")
            return errs, False
        if did is not None and value.get("design") is not None:
            return ["design: give either a draft_id or a design, not both"], False
        if did is None and value.get("design") is None:
            if value.get("composition") is not None:
                errs.append("composition: needs a draft_id")
            return errs, not errs
        g = target(value)
        did = did or g.draft_id if not isinstance(g, str) else did
        if isinstance(g, str):
            return [g], False
        allowed_m = {m.code for m in g.measurements}
        allowed_p = {p.code for p in g.parameters}
        for kind, allowed in (("measurements", allowed_m), ("parameters", allowed_p)):
            for i, v in enumerate(value[kind]):
                code = code_of(g, did, v)
                if code is None or code not in allowed:
                    errs.append(f"{kind}/{i}/code: '{v['code']}' is not a code of the chosen garment")
                elif not _quoted(text, v["evidence"], v["value"]):
                    errs.append(f"{kind}/{i}/evidence: must quote the source text containing the value")
        return errs, bool(value["questions"])

    res = gateway.run(
        tenant_id=tenant_id,
        policy=policy,
        template=GARMENT_INTAKE,
        output_schema=GARMENT_INTAKE_V2,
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
    if out["draft_id"] is None and out.get("design") is None:
        names = "; ".join(f"{g.display_name}" for g in catalogue)
        return GarmentIntake(
            "needs_garment",
            None,
            style_notes=list(out["style_notes"]),
            questions=[f"Which garment would you like? Available drafts: {names}."] + questions,
            image=image_note,
            record=res.record,
        )
    chosen = target(out)
    assert not isinstance(chosen, str)  # the domain check accepted it
    g = chosen
    issues: list[str] = []
    for v in out["measurements"] + out["parameters"]:
        v["code"] = code_of(g, out["draft_id"] or g.draft_id, v)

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
    # The book's shoulder is half the shoulder width; a full width is a common slip.
    for v in measurements:
        if v["code"] == "shoulder" and v["value_mm"] > MAX_HALF_SHOULDER_MM:
            half = v["value_mm"] / 20
            issues.append(f"Shoulder {v['original_value']:g} {v['original_unit']} looks like the full shoulder width.")
            questions.append(
                f"The shoulder here is half the shoulder width (centre of the back neck to the shoulder point). "
                f"You gave {v['original_value']:g} {v['original_unit']} — is that the full width? "
                f"Then enter {half:g} cm."
            )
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
