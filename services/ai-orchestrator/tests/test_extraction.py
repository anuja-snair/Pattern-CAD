"""P1-037: text measurement and style intake produce unconfirmed, contract-valid drafts."""

from __future__ import annotations

from pattern_ai.extraction import extract_measurements, extract_style
from pattern_ai.gateway import Gateway, Status
from pattern_ai.providers import MockProvider
from pattern_ai.schemas import contract, errors

from .conftest import POLICY

FULL = "Girth A: 84 cm, girth b is 100 cm and length a = 1050 mm. Length B 8 in."


def run_m(gateway, tenant, mreg, text):  # type: ignore[no-untyped-def]
    return extract_measurements(
        gateway, tenant_id=tenant, policy=POLICY, text=text, registry=mreg, garment_family="trouser"
    )


def test_complete_text_gives_unconfirmed_contract_valid_draft(gateway, tenant, mreg):
    out = run_m(gateway, tenant, mreg, FULL)
    assert out.status is Status.VALIDATED and out.questions == []
    d = out.draft
    assert d is not None and d["status"] == "needs_confirmation"
    assert errors(contract("body-profile"), d) == []
    got = {m["code"]: m["value_mm"] for m in d["measurements"]}
    assert got == {
        "synthetic_girth_a": 840.0,
        "synthetic_girth_b": 1000.0,
        "synthetic_length_a": 1050.0,
        "synthetic_length_b": 203.2,
    }
    for m in d["measurements"]:
        assert m["source"]["kind"] == "customer_text" and "confirmed_by" not in m["source"]
        assert m["source"]["evidence_ref"].lower() in FULL.lower()


def test_missing_required_asks_one_question_at_a_time(gateway, tenant, mreg):
    out = run_m(gateway, tenant, mreg, "girth a 84 cm")
    assert out.status is Status.NEEDS_CLARIFICATION
    assert len(out.questions) == 2 and out.next_question == out.questions[0]
    assert "Girth B" in out.questions[0] or "girth b" in out.questions[0].lower()
    # Nothing was imputed for the missing values.
    assert [m["code"] for m in out.draft["measurements"]] == ["synthetic_girth_a"]


def test_contradiction_is_reported_not_resolved(gateway, tenant, mreg):
    out = run_m(gateway, tenant, mreg, FULL + " Actually girth a: 86 cm.")
    assert any(i.code == "contradiction" and i.field == "synthetic_girth_a" for i in out.issues)
    assert "synthetic_girth_a" not in {m["code"] for m in out.draft["measurements"]}
    assert out.status is Status.NEEDS_CLARIFICATION


def test_same_value_in_two_units_is_not_a_contradiction(gateway, tenant, mreg):
    out = run_m(gateway, tenant, mreg, FULL + " (girth a: 840 mm)")
    assert not out.issues and out.status is Status.VALIDATED


def test_finished_garment_measurement_is_not_a_body_measurement(gateway, tenant, mreg):
    out = run_m(gateway, tenant, mreg, "Girth B 100 cm, length a 1050 mm, finished garment girth a: 90 cm")
    assert any(i.code == "non_body_measurement" for i in out.issues)
    assert "synthetic_girth_a" not in {m["code"] for m in out.draft["measurements"]}


def test_implausible_value_is_flagged(gateway, tenant, mreg):
    out = run_m(gateway, tenant, mreg, "girth a 8 cm, girth b 100 cm, length a 1050 mm")
    assert any(i.code == "implausible_value" for i in out.issues) and out.status is Status.NEEDS_CLARIFICATION


def test_hallucinated_or_unknown_output_never_reaches_the_draft(tenant, mreg):
    fabricated = {
        "candidates": [
            {"code": "synthetic_girth_a", "value": 99, "unit": "cm", "kind": "body", "confidence": 1, "evidence": "99"}
        ],
        "questions": [],
    }
    unknown = {
        "candidates": [{"code": "waist", "value": 84, "unit": "cm", "kind": "body", "confidence": 1, "evidence": "84"}],
        "questions": [],
    }
    for bad in (fabricated, unknown):
        gw = Gateway([MockProvider(handlers={"measurement_extraction": lambda r, b=bad: b})])
        out = run_m(gw, tenant, mreg, "girth a 84 cm")
        assert out.status is Status.REJECTED and out.draft is None
        assert out.record is not None and out.record.attempts[-1].outcome == "domain_invalid"


def test_long_input_is_refused(gateway, tenant, mreg):
    out = run_m(gateway, tenant, mreg, "girth a 84 cm " * 2000)
    assert out.status is Status.REJECTED and out.issues[0].code == "input_too_long"


def test_style_draft(gateway, tenant, sreg):
    out = extract_style(
        gateway,
        tenant_id=tenant,
        policy=POLICY,
        text="Trousers, single pleat, regular fit, button fly, turn up hem, no belt loops.",
        registry=sreg,
    )
    d = out.draft
    assert d is not None and errors(contract("style-spec"), d) == []
    vals = {a["code"]: a["value"] for a in d["attributes"]}
    assert vals == {
        "front_style": "single_pleat",
        "fit_category": "regular",
        "closure": "button_fly",
        "hem_finish": "turn_up",
        "belt_loops": False,
    }
    assert all(a["confirmed"] is False and a["source_kind"] == "text_inference" for a in d["attributes"])
    assert out.status is Status.VALIDATED


def test_style_missing_required_and_conflict(gateway, tenant, sreg):
    out = extract_style(
        gateway, tenant_id=tenant, policy=POLICY, text="trousers, slim or relaxed, I am not sure", registry=sreg
    )
    assert out.status is Status.NEEDS_CLARIFICATION
    assert any(i.code == "contradiction" and i.field == "fit_category" for i in out.issues)
    assert any("front style" in q for q in out.questions)
