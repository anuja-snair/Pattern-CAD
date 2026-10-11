"""Canonical JSON and strict parsing shared by the gateway and its records."""

from __future__ import annotations

import hashlib
import json
from typing import Any


def canonical(value: Any) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)


def sha256_of(value: Any) -> str:
    return hashlib.sha256(canonical(value).encode()).hexdigest()


class StrictJSONError(ValueError):
    pass


def _no_dupes(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    out: dict[str, Any] = {}
    for k, v in pairs:
        if k in out:
            raise StrictJSONError(f"duplicate key '{k}'")
        out[k] = v
    return out


def _no_constants(name: str) -> Any:
    raise StrictJSONError(f"non-finite number {name}")


def parse_strict(text: str, max_bytes: int = 256_000) -> Any:
    """Parse exactly one JSON value: no prose wrapper, no duplicates, no NaN/Infinity.

    There is deliberately no tolerant extraction (M3-080.2): a model reply that is
    not clean JSON is a failure that goes to the bounded repair loop.
    """
    if len(text.encode()) > max_bytes:
        raise StrictJSONError("output exceeds the size budget")
    try:
        return json.loads(text, object_pairs_hook=_no_dupes, parse_constant=_no_constants)
    except json.JSONDecodeError as e:
        raise StrictJSONError(f"not valid JSON: {e.msg}") from None
