"""JSON Schemas for structured outputs.

Product contracts live in ``contracts/json-schema``; model-facing *draft* output
schemas (what a provider may return before domain post-processing) are defined
here and versioned with the prompt templates.
"""

from __future__ import annotations

import functools
import json
import os
import pathlib
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker


def contracts_dir() -> pathlib.Path:
    env = os.environ.get("PATTERN_CONTRACTS_DIR")
    if env:
        return pathlib.Path(env)
    for parent in pathlib.Path(__file__).resolve().parents:
        cand = parent / "contracts" / "json-schema"
        if cand.is_dir():
            return cand
    raise FileNotFoundError("contracts/json-schema not found; set PATTERN_CONTRACTS_DIR")


@functools.cache
def contract(name: str) -> dict[str, Any]:
    with open(contracts_dir() / f"{name}.schema.json", encoding="utf-8") as fh:
        doc: dict[str, Any] = json.load(fh)
    return doc


def validator(schema: dict[str, Any]) -> Draft202012Validator:
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema, format_checker=FormatChecker())


def errors(schema: dict[str, Any], instance: Any, limit: int = 20) -> list[str]:
    out = []
    for e in sorted(validator(schema).iter_errors(instance), key=lambda e: list(e.absolute_path)):
        path = "/".join(str(p) for p in e.absolute_path) or "<root>"
        out.append(f"{path}: {e.message[:200]}")
        if len(out) >= limit:
            break
    return out


_CODE = {"type": "string", "pattern": "^[a-z][a-z0-9_]{1,63}$"}
_CONF = {"type": "number", "minimum": 0, "maximum": 1}
_EVIDENCE = {"type": "string", "maxLength": 300}

MEASUREMENT_DRAFT_V1: dict[str, Any] = {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "$id": "pattern-ai/measurement-extraction/1",
    "type": "object",
    "additionalProperties": False,
    "required": ["candidates", "questions"],
    "properties": {
        "candidates": {
            "type": "array",
            "maxItems": 64,
            "items": {
                "type": "object",
                "additionalProperties": False,
                "required": ["code", "value", "unit", "kind", "confidence", "evidence"],
                "properties": {
                    "code": _CODE,
                    "value": {"type": "number", "exclusiveMinimum": 0, "maximum": 100000},
                    "unit": {"enum": ["mm", "cm", "in"]},
                    "kind": {"enum": ["body", "finished_garment", "ease"]},
                    "side": {"enum": ["none", "left", "right"]},
                    "confidence": _CONF,
                    "evidence": _EVIDENCE,
                },
            },
        },
        "questions": {"type": "array", "maxItems": 16, "items": {"type": "string", "maxLength": 300}},
    },
}

STYLE_DRAFT_V1: dict[str, Any] = {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "$id": "pattern-ai/style-extraction/1",
    "type": "object",
    "additionalProperties": False,
    "required": ["garment_family", "attributes", "questions"],
    "properties": {
        "garment_family": {"enum": ["trouser", "shirt", "waistcoat", "jacket", "other", "unknown"]},
        "attributes": {
            "type": "array",
            "maxItems": 64,
            "items": {
                "type": "object",
                "additionalProperties": False,
                "required": ["code", "value", "confidence", "evidence"],
                "properties": {
                    "code": _CODE,
                    "value": {"type": ["string", "boolean"], "maxLength": 64},
                    "confidence": _CONF,
                    "evidence": _EVIDENCE,
                },
            },
        },
        "questions": {"type": "array", "maxItems": 16, "items": {"type": "string", "maxLength": 300}},
    },
}
