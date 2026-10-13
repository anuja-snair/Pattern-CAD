"""Redaction before provider calls (M3-070, M4-090).

Prefer structured, minimal fields; free text is scrubbed of contact details and
secrets-like tokens. Only counts per category are recorded, never the values.
"""

from __future__ import annotations

import re
from collections import Counter
from typing import Any

PATTERNS: dict[str, re.Pattern[str]] = {
    "email": re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}"),
    "url": re.compile(r"\bhttps?://\S+", re.IGNORECASE),
    "secret": re.compile(r"\b(?:sk|pk|api|key|token)[-_][A-Za-z0-9]{12,}\b", re.IGNORECASE),
    # Phone-like: 8+ digits possibly separated; checked after measurements are unlikely to match
    # (measurements are short numbers with units).
    # A sentence-ending full stop may follow; a decimal point ("1.5") may not (found by P1-040).
    "phone": re.compile(r"(?<![\w.])\+?\d[\d\s().-]{7,}\d(?!\w)(?!\.\d)"),
}


def _phone_like(s: str) -> bool:
    """International prefix, phone punctuation, or one long digit run.

    Space-separated short numbers ("82 90 100 76") are measurement lists, not
    phones; a space-only national number is therefore not redacted (recorded
    limitation — prefer structured fields over free text).
    """
    digits = sum(c.isdigit() for c in s)
    return digits >= 9 and (s.startswith("+") or "-" in s or "(" in s or bool(re.search(r"\d{9,}", s)))


# Identifiers (UUIDs) are not contact details. Their all-digit groups used to be
# redacted as phone numbers about 1 time in 80, corrupting IDs the model must
# echo back (the intermittent planner failure recorded as R-0014).
_UUID = re.compile(r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b")


def redact_text(text: str, counts: Counter[str]) -> str:
    for kind, pat in PATTERNS.items():
        ids = [m.span() for m in _UUID.finditer(text)] if kind == "phone" else []

        def sub(m: re.Match[str], kind: str = kind, ids: list[tuple[int, int]] = ids) -> str:
            # A run of short numbers ("82 90 100") is measurements, not a phone number.
            if kind == "phone" and not _phone_like(m.group(0)):
                return m.group(0)
            if any(a <= m.start() and m.end() <= b for a, b in ids):
                return m.group(0)
            counts[kind] += 1
            return f"[REDACTED_{kind.upper()}]"

        text = pat.sub(sub, text)
    return text


def redact(value: Any, counts: Counter[str] | None = None) -> tuple[Any, dict[str, int]]:
    counts = counts if counts is not None else Counter()

    def walk(v: Any) -> Any:
        if isinstance(v, str):
            return redact_text(v, counts)
        if isinstance(v, list):
            return [walk(x) for x in v]
        if isinstance(v, dict):
            return {k: walk(x) for k, x in v.items()}
        return v

    out = walk(value)
    return out, dict(sorted(counts.items()))
