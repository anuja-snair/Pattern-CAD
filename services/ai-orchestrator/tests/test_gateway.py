"""P1-036: provider gateway and deterministic mock."""

from __future__ import annotations

import dataclasses
import uuid

from pattern_ai.gateway import Gateway, Status, TenantAiPolicy
from pattern_ai.prompts import MEASUREMENT_INTAKE, REGISTRY, PromptTemplate
from pattern_ai.providers import MockProvider, ProviderError, ProviderInfo
from pattern_ai.redaction import redact
from pattern_ai.schemas import MEASUREMENT_DRAFT_V1

TENANT = uuid.uuid4()
POLICY = TenantAiPolicy(ai_enabled=True, allowed_providers=frozenset({"mock", "mock-b"}))
GOOD = {
    "candidates": [
        {"code": "synthetic_girth_a", "value": 82, "unit": "cm", "kind": "body", "confidence": 0.9, "evidence": "82"}
    ],
    "questions": [],
}


def run(gw: Gateway, policy: TenantAiPolicy = POLICY, **kw):  # type: ignore[no-untyped-def]
    return gw.run(
        tenant_id=TENANT,
        policy=policy,
        template=MEASUREMENT_INTAKE,
        output_schema=MEASUREMENT_DRAFT_V1,
        payload={"untrusted_evidence": {"text": "girth a 82 cm, call me on +44 7700 900123 or a@b.com"}},
        **kw,
    )


def test_mock_is_deterministic_and_record_has_no_content():
    m1 = MockProvider(handlers={"measurement_extraction": lambda r: GOOD})
    m2 = MockProvider(handlers={"measurement_extraction": lambda r: GOOD})
    a, b = run(Gateway([m1])), run(Gateway([m2]))
    assert a.status is Status.VALIDATED and a.output == b.output == GOOD
    assert m1.calls == m2.calls  # identical request hashes
    rec = a.record
    assert rec.template == "measurement_intake@1" and len(rec.template_sha256) == 64
    assert rec.system_policy_version == "system-policy/0.1"
    assert rec.redactions == {"email": 1, "phone": 1}
    assert rec.attempts[0].provider == "mock" and rec.attempts[0].outcome == "ok"
    assert "girth" not in repr(rec) and "a@b.com" not in repr(rec)


def test_redaction_reaches_the_provider():
    seen = {}

    def handler(r):  # type: ignore[no-untyped-def]
        seen["text"] = r.payload["untrusted_evidence"]["text"]
        return GOOD

    run(Gateway([MockProvider(handlers={"measurement_extraction": handler})]))
    assert "a@b.com" not in seen["text"] and "7700" not in seen["text"] and "82 cm" in seen["text"]
    # Runs of short measurement numbers are not mistaken for phone numbers.
    assert redact("sizes 82 90 100 76")[0] == "sizes 82 90 100 76"


def test_bounded_repair_then_success():
    m = MockProvider(script=["Sure! here is JSON: {}", '{"candidates": [], "questions": [], "extra": 1}'])
    m.handlers["measurement_extraction"] = lambda r: GOOD
    res = run(Gateway([m], max_repairs=2))
    assert res.status is Status.VALIDATED
    assert [a.outcome for a in res.record.attempts] == ["invalid_json", "schema_invalid", "ok"]


def test_strict_parsing_rejects_duplicates_nan_and_prose():
    for bad in ['{"candidates": [], "candidates": [], "questions": []}', '{"candidates": NaN}', "```json\n{}\n```"]:
        res = run(Gateway([MockProvider(script=[bad, bad])]))
        assert res.status is Status.REJECTED and res.output is None


def test_fallback_on_outage_and_on_invalid_output():
    down = MockProvider(script=[ProviderError("503")])
    backup = MockProvider(
        info=ProviderInfo("mock-b", "m2", "1", "local", "local", "none"),
        handlers={"measurement_extraction": lambda r: GOOD},
    )
    res = run(Gateway([down, backup]))
    assert res.status is Status.VALIDATED
    assert [a.outcome for a in res.record.attempts] == ["provider_error", "ok"]
    junk = MockProvider(script=["nope", "nope"])
    backup2 = dataclasses.replace(backup, script=[], calls=[])
    res2 = run(Gateway([junk, backup2], max_repairs=1))
    assert res2.status is Status.VALIDATED and res2.record.attempts[-1].provider == "mock-b"


def test_policy_controls():
    m = MockProvider(handlers={"measurement_extraction": lambda r: GOOD})
    off = dataclasses.replace(POLICY, ai_enabled=False)
    assert run(Gateway([m]), off).record.reason == "ai_disabled_for_tenant" and m.calls == []
    not_allowed = dataclasses.replace(POLICY, allowed_providers=frozenset({"other"}))
    assert run(Gateway([m]), not_allowed).record.reason == "no_permitted_provider"
    retaining = MockProvider(
        info=ProviderInfo("mock", "m", "1", "local", "local", "provider_default"),
        handlers={"measurement_extraction": lambda r: GOOD},
    )
    assert run(Gateway([retaining])).record.reason == "no_permitted_provider"
    assert run(Gateway([m]), modalities=("text", "image")).record.reason == "image_consent_missing"


def test_domain_check_drives_repair_and_clarification():
    m = MockProvider(handlers={"measurement_extraction": lambda r: GOOD})
    res = run(Gateway([m]), domain_check=lambda v: ([], True))
    assert res.status is Status.NEEDS_CLARIFICATION
    res2 = run(Gateway([m], max_repairs=1), domain_check=lambda v: (["unknown code"], False))
    assert res2.status is Status.REJECTED and res2.errors == ("unknown code",)
    assert len(m.calls) == 3  # 1 + (1 initial + 1 repair)


def test_cost_limit_and_template_immutability():
    pricey = MockProvider(
        info=ProviderInfo("mock", "m", "1", "local", "local", "none", cost_per_1k_input=1000.0),
        script=["bad", "bad"],
    )
    res = run(Gateway([pricey], max_repairs=3))
    assert res.record.reason == "cost_limit_reached" and len(res.record.attempts) == 1
    try:
        REGISTRY.register(PromptTemplate("measurement_intake", 1, "x", "y", "changed"))
    except ValueError:
        pass
    else:
        raise AssertionError("re-registering a template version must fail")


def test_phone_at_sentence_end_is_redacted_but_decimals_are_not():
    """Regression found by the P1-040 evaluation suite."""
    from collections import Counter

    from pattern_ai.redaction import redact_text

    c: Counter[str] = Counter()
    out = redact_text("Call +44 20 7946 0958. Girth 84.5 cm, ratio 1234567.891", c)
    assert "[REDACTED_PHONE]." in out and "84.5" in out and c["phone"] == 1
