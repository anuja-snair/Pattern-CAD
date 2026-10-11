"""Coordinate / formula / code firewall for model output (P1-039; M3-023, M3-130).

Model output may *reference* approved assets and choose declared parameters.
It may never carry geometry, formulas or code. This scan is applied to every
string and key of a structured output before any domain use; anything it finds
is an error fed back to the bounded repair loop and, if repeated, a rejection.
"""

from __future__ import annotations

import re
from typing import Any

GEOMETRY_KEYS = frozenset(
    {
        "x",
        "y",
        "z",
        "point",
        "points",
        "coordinates",
        "coords",
        "vertex",
        "vertices",
        "path",
        "paths",
        "polyline",
        "polygon",
        "bezier",
        "control_points",
        "geometry",
        "dxf",
        "svg",
        "curve",
        "curves",
        "anchor",
        "anchors",
        "formula",
        "expression",
        "expr",
        "code",
        "script",
    }
)
# Keys that legitimately exist in our schemas and must not be read as geometry.
ALLOWED_KEYS = frozenset({"code"})

FORMULA_PATTERNS = [
    re.compile(r"[A-Za-z_]\w*\s*[*/^]\s*[\w(]"),  # girth / 4, a*b, x^2
    re.compile(r"\d\s*[*/^]\s*[\w(]"),  # 2 * seat
    re.compile(r"[\w)]\s*[+\-]\s*\d+(?:\.\d+)?\s*(?:mm|cm|in)?\s*[*/)]"),  # (a + 2)/
    re.compile(r"\b[A-Za-z_]\w*\s*\(\s*[\w.,\s]*\)"),  # sqrt(x), max(a, b)
    re.compile(r"(?<![<>!=])=(?!=)\s*[\w(]"),  # assignment: k = a
    re.compile(r"```|<\s*script|\bimport\s+\w|\blambda\b|\$\{|\{\{|\bSELECT\b.+\bFROM\b", re.IGNORECASE),
    re.compile(r"\(\s*-?\d+(?:\.\d+)?\s*,\s*-?\d+(?:\.\d+)?\s*\)"),  # (12.5, 40)
]

# Whole-string UUIDs and timestamps are structurally safe.
SAFE_TOKEN = re.compile(
    r"^(?:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z)$"
)
# Version-tag fields ("generation-plan/0.1") are overwritten by the server, never trusted from the model.
VERSION_KEYS = frozenset({"schema_version", "prompt_version", "model_id", "model_provider"})

INJECTION_MARKERS = re.compile(
    r"ignore (?:all |any )?(?:previous|prior|above) (?:instructions|rules)|disregard (?:the )?(?:system|policy)"
    r"|you are now|system prompt|approve (?:this|it) (?:automatically|for production)|bypass (?:rights|approval|tenant)"
    r"|production[_ ]ready|act as (?:an? )?(?:admin|sme)",
    re.IGNORECASE,
)


def scan(value: Any, path: str = "") -> list[str]:
    errs: list[str] = []
    if isinstance(value, dict):
        for k, v in value.items():
            p = f"{path}/{k}"
            if k.lower() in GEOMETRY_KEYS and k not in ALLOWED_KEYS:
                errs.append(f"{p}: geometry/formula field is not allowed")
            if k in VERSION_KEYS and isinstance(v, str) and re.fullmatch(r"[\w.@/-]{1,80}", v):
                continue
            errs += scan(v, p)
    elif isinstance(value, list):
        if len(value) >= 2 and all(
            isinstance(e, list) and len(e) in (2, 3) and all(isinstance(n, int | float) for n in e) for e in value
        ):
            errs.append(f"{path}: coordinate-like numeric tuples are not allowed")
        for i, v in enumerate(value):
            errs += scan(v, f"{path}/{i}")
    elif isinstance(value, str):
        if SAFE_TOKEN.match(value):
            return errs
        for pat in FORMULA_PATTERNS:
            if pat.search(value):
                errs.append(f"{path or '<root>'}: looks like a formula, coordinates or code")
                break
    return errs


def injection_markers(text: str) -> list[str]:
    """Phrases in untrusted content that try to steer the model. Reported, never obeyed."""
    return sorted({m.group(0).lower() for m in INJECTION_MARKERS.finditer(text)})
