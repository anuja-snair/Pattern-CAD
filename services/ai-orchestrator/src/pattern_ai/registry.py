"""Read-only views of the Module 2 registries the assistant may reference.

The assistant never defines codes: every measurement code, style attribute and
option value it can emit comes from these registries (P1-022, P1-023).
"""

from __future__ import annotations

import json
import pathlib
from dataclasses import dataclass
from typing import Any


@dataclass(frozen=True)
class MeasurementDef:
    code: str
    label: str
    kind: str
    required: bool
    applies_to: tuple[str, ...]
    minimum_mm: float | None
    maximum_mm: float | None


@dataclass(frozen=True)
class StyleDef:
    code: str
    label: str
    value_type: str  # choice | flag
    values: tuple[str, ...]
    required: bool


@dataclass(frozen=True)
class MeasurementRegistry:
    registry_id: str
    version: int
    authority: str
    defs: dict[str, MeasurementDef]

    @staticmethod
    def from_json(doc: dict[str, Any]) -> MeasurementRegistry:
        defs = {}
        for code, d in doc["definitions"].items():
            if d["kind"] == "classification":
                continue  # classifications are observations, not numeric measurements
            rng = d.get("plausible_range") or {}
            defs[code] = MeasurementDef(
                code=code,
                label=d["label"],
                kind=d["kind"],
                required=d["requirement"] == "required",
                applies_to=tuple(d.get("applies_to", [])),
                minimum_mm=rng.get("minimum_mm"),
                maximum_mm=rng.get("maximum_mm"),
            )
        return MeasurementRegistry(doc["registry_id"], doc["version"], doc.get("authority", "unknown"), defs)

    @staticmethod
    def load(path: str | pathlib.Path) -> MeasurementRegistry:
        return MeasurementRegistry.from_json(json.loads(pathlib.Path(path).read_text(encoding="utf-8")))

    def for_garment(self, family: str) -> list[MeasurementDef]:
        return [d for d in self.defs.values() if not d.applies_to or family in d.applies_to]

    def allow_list(self, family: str) -> list[dict[str, Any]]:
        return [{"code": d.code, "label": d.label, "kind": d.kind} for d in self.for_garment(family)]


@dataclass(frozen=True)
class StyleRegistry:
    registry_id: str
    version: int
    garment_family: str
    defs: dict[str, StyleDef]

    @staticmethod
    def from_json(doc: dict[str, Any]) -> StyleRegistry:
        defs = {}
        for d in doc["definitions"]:
            vt = d["value_type"]
            defs[d["code"]] = StyleDef(
                code=d["code"],
                label=d["label"],
                value_type=vt["type"],
                values=tuple(vt.get("values", [])),
                required=bool(d.get("required")),
            )
        return StyleRegistry(doc["registry_id"], doc["version"], doc["garment_family"], defs)

    @staticmethod
    def load(path: str | pathlib.Path) -> StyleRegistry:
        return StyleRegistry.from_json(json.loads(pathlib.Path(path).read_text(encoding="utf-8")))

    def allow_list(self) -> list[dict[str, Any]]:
        out: list[dict[str, Any]] = []
        for d in self.defs.values():
            item: dict[str, Any] = {"code": d.code, "label": d.label, "type": d.value_type}
            if d.value_type == "choice":
                item["values"] = list(d.values)
            out.append(item)
        return out
