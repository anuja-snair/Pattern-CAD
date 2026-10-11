"""P1-038: tenant/rights/approval filters apply before ranking — two tenants, real PostgreSQL."""

from __future__ import annotations

import copy
import json
import uuid
from datetime import date

import psycopg
import pytest
from pattern_ai.db import TenantDb
from pattern_ai.retrieval import RetrievalQuery, search

from .conftest import FIX

TENANT_A, TENANT_B = uuid.uuid4(), uuid.uuid4()
TODAY = date(2026, 10, 11)
BASE = json.loads((FIX / "block_manifest.json").read_text())
MEAS = {"synthetic_girth_a": 840.0, "synthetic_girth_b": 1000.0, "synthetic_length_a": 1050.0}
NAMES: dict[uuid.UUID, str] = {}


def rights(c, tenant, uses=("retrieval",), start=date(2026, 1, 1), end=None, geo=None):  # type: ignore[no-untyped-def]
    rid = uuid.uuid4()
    c.execute(
        "INSERT INTO pattern.rights_records (rights_record_id, tenant_id, owner_name, evidence_ref, permitted_uses,"
        " geography, redistribution_policy, effective_from, expires_at) VALUES (%s,%s,'Owner','ev',%s,%s,'none',%s,%s)",
        (rid, tenant, list(uses), geo, start, end),
    )
    return rid


def block(c, name, tenant, rights_id, *, lifecycle="approved", labels=(), version=1, code=None, **manifest):  # type: ignore[no-untyped-def]
    m = copy.deepcopy(BASE)
    m.update(block_id=str(uuid.uuid4()), revision_id=str(uuid.uuid4()), label=name.replace("_", " "))
    m.update(manifest)
    aid = uuid.uuid4()
    c.execute(
        "INSERT INTO pattern.catalog_assets (asset_id, tenant_id, kind, code, version, lifecycle, rights_record_id,"
        " restriction_labels, manifest) VALUES (%s,%s,'block_template',%s,%s,%s,%s,%s,%s)",
        (aid, tenant, code or name, version, lifecycle, rights_id, list(labels), json.dumps(m)),
    )
    NAMES[aid] = name
    return aid


@pytest.fixture(scope="module")
def db(database_url: str) -> TenantDb:
    with psycopg.connect(database_url, autocommit=True) as c:
        for t in (TENANT_A, TENANT_B):
            c.execute("INSERT INTO pattern.tenants VALUES (%s, %s, %s)", (t, f"t-{t.hex[:8]}", "Tenant"))
        g_ok = rights(c, None)
        a_ok = rights(c, TENANT_A)
        b_ok = rights(c, TENANT_B)
        block(c, "a_own_regular", TENANT_A, a_ok)
        block(c, "b_own_regular", TENANT_B, b_ok)  # must never reach tenant A
        block(c, "global_regular", None, g_ok)
        block(c, "global_slim", None, g_ok, fit_category="slim")
        block(c, "global_expired", None, rights(c, None, end=date(2026, 6, 1)))
        block(c, "global_future", None, rights(c, None, start=date(2027, 1, 1)))
        block(c, "global_no_retrieval_right", None, rights(c, None, uses=("display",)))
        block(c, "global_geo_eu", None, rights(c, None, geo="EU"))
        block(c, "global_draft", None, g_ok, lifecycle="draft")
        block(c, "global_retired", None, g_ok, lifecycle="retired")
        block(c, "global_synthetic", None, g_ok, labels=("SYNTHETIC_NOT_FOR_PRODUCTION",))
        block(c, "global_shirt", None, g_ok, garment_family="shirt")
        block(c, "global_versioned", None, g_ok, version=1)
        block(c, "global_versioned_v2", None, g_ok, version=2, code="global_versioned")
        # Rights record owned by tenant B attached to a tenant-A asset is invisible to A (fail closed).
        block(c, "a_with_b_rights", TENANT_A, b_ok)
    return TenantDb(database_url)


def names(bundle) -> set[str]:  # type: ignore[no-untyped-def]
    return {NAMES[i.asset_id] for i in bundle.items}


def q(**kw) -> RetrievalQuery:  # type: ignore[no-untyped-def]
    base = dict(kind="block_template", garment_family="trouser", measurements_mm=MEAS, k=50)
    base.update(kw)
    return RetrievalQuery(**base)


def test_filters_apply_before_ranking(db):
    seen: list[str] = []
    bundle = search(
        db, TENANT_A, q(), today=TODAY, on_candidates=lambda rows: seen.extend(str(r["code"]) for r in rows)
    )
    forbidden = {
        "b_own_regular",
        "global_expired",
        "global_future",
        "global_no_retrieval_right",
        "global_geo_eu",
        "global_draft",
        "global_retired",
        "global_synthetic",
        "a_with_b_rights",
    }
    assert not forbidden & set(seen), "ranking saw rows that should have been filtered"
    assert names(bundle) == {"a_own_regular", "global_regular", "global_slim", "global_versioned_v2"}
    assert bundle.incompatible == 1  # shirt filtered structurally, after the rights filter


def test_tenant_b_sees_its_own_but_never_a(db):
    got = names(search(db, TENANT_B, q(), today=TODAY))
    assert "b_own_regular" in got and "a_own_regular" not in got


def test_structured_compatibility_and_scores(db):
    bundle = search(db, TENANT_A, q(fit_category="regular", text="regular trouser"), today=TODAY)
    top = bundle.items[0]
    assert top.score.structured == 1.0 and top.score.total >= bundle.items[-1].score.total
    assert all(i.score.vector is None for i in bundle.items)
    slim = next(i for i in bundle.items if NAMES[i.asset_id] == "global_slim")
    assert slim.score.structured < 1.0 and any("fit_category" in n for n in slim.compatibility)
    # Stable references a planner may use.
    assert all(set(i.ref) == {"id", "revision_id"} for i in bundle.items)


def test_missing_or_out_of_range_measurements_exclude_blocks(db):
    assert search(db, TENANT_A, q(measurements_mm={"synthetic_girth_a": 840.0}), today=TODAY).items == ()
    out = dict(MEAS, synthetic_girth_a=2000.0)
    assert search(db, TENANT_A, q(measurements_mm=out), today=TODAY).items == ()


def test_explicit_opt_ins(db):
    assert "global_synthetic" in names(search(db, TENANT_A, q(allow_synthetic=True), today=TODAY))
    assert "global_geo_eu" in names(search(db, TENANT_A, q(geography="EU"), today=TODAY))
    # Expiry is evaluated against the query date.
    assert "global_expired" in names(search(db, TENANT_A, q(), today=date(2026, 5, 1)))


def test_query_validation():
    with pytest.raises(ValueError):
        RetrievalQuery(kind="anything", garment_family="trouser")
    with pytest.raises(ValueError):
        RetrievalQuery(kind="block_template", garment_family="trouser", k=0)
