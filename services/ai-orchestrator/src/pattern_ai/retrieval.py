"""Rights-filtered catalogue retrieval (P1-038; M3-040..M3-050, M4-100).

Pipeline, in this order (M3-050):

1. **tenant / rights / approval filter — in SQL, before anything is scored.**
   Row-level security limits rows to the tenant's own and global assets; the
   query additionally requires lifecycle ``approved``, a rights record that
   permits ``retrieval``, is in force today, matches the geography (if any) and
   belongs to the same tenant or is global; restricted (synthetic) assets are
   excluded unless the caller explicitly allows them. Fail closed.
2. structured compatibility (garment family, drafting method, fit category,
   required measurements present and inside the block's supported ranges);
3. lexical scoring (token overlap with code/label/description);
4. rerank + deduplicate (one revision per kind/code, highest version);
5. evidence bundle with stable IDs and per-component scores.

Vector similarity is not used in Phase 1 (no embedding model approved); the
score components leave room for it. Module 2 revalidates compatibility before
any execution — ranking never overrides domain checks.
"""

from __future__ import annotations

import re
import uuid
from collections.abc import Callable
from dataclasses import dataclass, field
from datetime import date
from typing import Any

from .db import TenantDb

SYNTHETIC = "SYNTHETIC_NOT_FOR_PRODUCTION"
KINDS = ("block_template", "drafting_recipe", "alteration_rule", "measurement_definition", "pom_definition")
W_STRUCTURED, W_LEXICAL = 0.6, 0.4


@dataclass(frozen=True)
class RetrievalQuery:
    kind: str
    garment_family: str
    text: str = ""
    method_id: str | None = None
    fit_category: str | None = None
    measurements_mm: dict[str, float] = field(default_factory=dict)  # confirmed values only
    geography: str | None = None
    allow_synthetic: bool = False
    k: int = 5

    def __post_init__(self) -> None:
        if self.kind not in KINDS:
            raise ValueError(f"unknown catalogue kind {self.kind}")
        if not 1 <= self.k <= 50:
            raise ValueError("k must be in 1..50")


@dataclass(frozen=True)
class ScoreComponents:
    structured: float
    lexical: float
    vector: float | None
    total: float


@dataclass(frozen=True)
class EvidenceItem:
    asset_id: uuid.UUID
    kind: str
    code: str
    version: int
    ref: dict[str, str]  # {"id", "revision_id"} — what a plan may reference
    tenant_scope: str  # "tenant" | "global"
    rights_record_id: uuid.UUID
    restriction_labels: tuple[str, ...]
    score: ScoreComponents
    compatibility: tuple[str, ...]
    manifest: dict[str, Any]


@dataclass(frozen=True)
class EvidenceBundle:
    query: RetrievalQuery
    items: tuple[EvidenceItem, ...]
    considered: int  # rows that passed the tenant/rights/approval filter
    incompatible: int

    def refs(self) -> set[tuple[str, str]]:
        return {(i.ref["id"], i.ref["revision_id"]) for i in self.items}


FILTER_SQL = """
SELECT c.asset_id, c.tenant_id, c.kind, c.code, c.version, c.rights_record_id,
       c.restriction_labels, c.manifest
FROM pattern.catalog_assets c
JOIN pattern.rights_records r ON r.rights_record_id = c.rights_record_id
WHERE c.kind = %(kind)s
  AND c.lifecycle = 'approved'
  AND (c.tenant_id IS NULL OR c.tenant_id = pattern.current_tenant())
  AND (r.tenant_id IS NULL OR r.tenant_id = c.tenant_id OR r.tenant_id = pattern.current_tenant())
  AND 'retrieval' = ANY (r.permitted_uses)
  AND r.effective_from <= %(today)s
  AND (r.expires_at IS NULL OR r.expires_at >= %(today)s)
  AND (r.geography IS NULL OR r.geography = %(geography)s)
  AND (%(allow_synthetic)s OR NOT (%(synthetic)s = ANY (c.restriction_labels)))
ORDER BY c.code, c.version DESC, c.asset_id
LIMIT 1000
"""

_TOKEN = re.compile(r"[a-z0-9]+")


def _tokens(s: str) -> set[str]:
    return set(_TOKEN.findall(s.replace("_", " ").lower()))


def _ref(kind: str, m: dict[str, Any]) -> dict[str, str] | None:
    key = {"block_template": "block_id", "alteration_rule": "rule_id", "drafting_recipe": "recipe_id"}.get(kind)
    if key and key in m and "revision_id" in m:
        return {"id": str(m[key]), "revision_id": str(m["revision_id"])}
    if "id" in m and "revision_id" in m:
        return {"id": str(m["id"]), "revision_id": str(m["revision_id"])}
    return None


def compatibility(q: RetrievalQuery, kind: str, m: dict[str, Any]) -> tuple[bool, float, list[str]]:
    """Hard structured filter plus a structured score in [0, 1]."""
    notes: list[str] = []
    fam = m.get("garment_family")
    if fam is not None and fam != q.garment_family:
        return False, 0.0, [f"garment_family {fam} != {q.garment_family}"]
    checks, passed = 0, 0
    if kind == "block_template":
        method = (m.get("drafting_method") or {}).get("method_id")
        if q.method_id and method != q.method_id:
            return False, 0.0, [f"method {method} != {q.method_id}"]
        for code in m.get("required_measurements", []):
            if code not in q.measurements_mm:
                return False, 0.0, [f"missing confirmed measurement {code}"]
        for code, rng in (m.get("supported_measurement_ranges") or {}).items():
            if code in q.measurements_mm:
                checks += 1
                v = q.measurements_mm[code]
                if not rng["minimum_mm"] <= v <= rng["maximum_mm"]:
                    return False, 0.0, [f"{code}={v} outside supported range"]
                passed += 1
        if q.fit_category:
            checks += 1
            if m.get("fit_category") == q.fit_category:
                passed += 1
            else:
                notes.append(f"fit_category {m.get('fit_category')} differs from requested {q.fit_category}")
    elif kind == "alteration_rule":
        methods = m.get("compatible_method_ids") or []
        if q.method_id and q.method_id not in methods:
            return False, 0.0, [f"rule not compatible with method {q.method_id}"]
        checks += 1
        passed += 1
    score = passed / checks if checks else 1.0
    notes.append(f"{passed}/{checks} structured checks matched" if checks else "no structured checks applicable")
    return True, score, notes


def search(
    db: TenantDb,
    tenant_id: uuid.UUID,
    q: RetrievalQuery,
    *,
    today: date | None = None,
    on_candidates: Callable[[list[dict[str, Any]]], None] | None = None,
) -> EvidenceBundle:
    params = {
        "kind": q.kind,
        "today": today or date.today(),
        "geography": q.geography,
        "allow_synthetic": q.allow_synthetic,
        "synthetic": SYNTHETIC,
    }
    with db.tenant_tx(tenant_id) as conn:
        rows = conn.execute(FILTER_SQL, params).fetchall()
    if on_candidates is not None:  # test hook: exactly what ranking is allowed to see
        on_candidates(rows)
    qtok = _tokens(q.text)
    scored: list[EvidenceItem] = []
    incompatible = 0
    for r in rows:
        m = r["manifest"] if isinstance(r["manifest"], dict) else {}
        ok, s_struct, notes = compatibility(q, q.kind, m)
        ref = _ref(q.kind, m)
        if not ok or ref is None:
            incompatible += 1
            continue
        doc = _tokens(" ".join([str(r["code"]), str(m.get("label", "")), str(m.get("description", ""))]))
        s_lex = len(qtok & doc) / len(qtok) if qtok else 0.0
        total = round(W_STRUCTURED * s_struct + W_LEXICAL * s_lex, 6)
        assert isinstance(r["asset_id"], uuid.UUID) and isinstance(r["rights_record_id"], uuid.UUID)
        scored.append(
            EvidenceItem(
                asset_id=r["asset_id"],
                kind=q.kind,
                code=str(r["code"]),
                version=int(r["version"]),  # type: ignore[call-overload]
                ref=ref,
                tenant_scope="global" if r["tenant_id"] is None else "tenant",
                rights_record_id=r["rights_record_id"],
                restriction_labels=tuple(r["restriction_labels"]),  # type: ignore[arg-type]
                score=ScoreComponents(round(s_struct, 6), round(s_lex, 6), None, total),
                compatibility=tuple(notes),
                manifest=m,
            )
        )
    # Deduplicate: one revision per code (rows are ordered version DESC), then rank.
    best: dict[str, EvidenceItem] = {}
    for it in scored:
        cur = best.get(it.code)
        if cur is None or it.version > cur.version:
            best[it.code] = it
    ranked = sorted(best.values(), key=lambda i: (-i.score.total, i.code, str(i.asset_id)))
    return EvidenceBundle(q, tuple(ranked[: q.k]), considered=len(rows), incompatible=incompatible)
