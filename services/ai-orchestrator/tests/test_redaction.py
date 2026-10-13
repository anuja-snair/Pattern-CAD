def test_identifiers_are_never_redacted_as_phone_numbers() -> None:
    """R-0014 root cause: an all-digit UUID group (1 in ~80 random IDs) was redacted as a phone."""
    import uuid as _uuid

    from pattern_ai.redaction import redact as _redact

    ids = ["30513f21-7115-4d4f-a92c-247740012127"] + [str(_uuid.uuid4()) for _ in range(2000)]
    for u in ids:
        assert _redact({"id": u})[0]["id"] == u
    out, counts = _redact({"t": "revision 30513f21-7115-4d4f-a92c-247740012127, phone +91 98765 43210"})
    assert "247740012127" in out["t"] and counts == {"phone": 1}
