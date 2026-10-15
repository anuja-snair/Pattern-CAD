"""SPIKE-024: new designs built from drafting blocks."""

from __future__ import annotations

import pytest
from pattern_ai.builder import BuildError, Design, build, read_design


def test_keys_are_canonical_and_round_trip() -> None:
    d = Design.make("dress", collar="shirt", sleeve="puff", cuff="yes", closure="front_ties", pockets="yes")
    assert d.neck == "high"  # a collar sits on a high neckline
    assert Design.parse(d.key()) == d
    for bad in ("build:", "build:coat", "build:dress;skirt=bubble", "mix:dress"):
        with pytest.raises(BuildError):
            Design.parse(bad)


def test_conflicting_choices_are_settled() -> None:
    top = Design.make("top", skirt="gathered", pockets="yes", sleeve="short", cuff="yes")
    assert (top.skirt, top.pockets, top.cuff) == ("none", "no", "no")
    assert Design.make("dress", collar="stand", closure="none").closure == "back_zip"


def test_the_built_draft_lists_its_pieces_fields_and_blocks() -> None:
    g = build(Design.make("dress", collar="shirt", sleeve="puff", cuff="yes", closure="front_ties", pockets="yes"))
    assert g.pieces == (
        "back_bodice",
        "front_bodice",
        "sleeve",
        "sleeve_cuff",
        "collar_stand",
        "collar",
        "front_skirt",
        "back_skirt",
        "waist_facing",
        "pocket_bag",
        "tie_strap",
    )
    assert {m.code for m in g.measurements} >= {"chest", "waist", "waist_length", "skirt_length", "sleeve_round"}
    assert g.draft_text is not None and all(f"piece {p} " in g.draft_text for p in g.pieces)
    assert any("Puffed sleeve" in b for b in g.mixed_from)


@pytest.mark.parametrize(
    "text, expected",
    [
        (
            "a sleeveless dress with a v neck and a full circle skirt",
            {"sleeve": "none", "neck": "v", "skirt": "full_circle"},
        ),
        (
            "relaxed top with mandarin collar and full sleeves with cuffs",
            {"collar": "stand", "sleeve": "full", "cuff": "yes"},
        ),
        ("dress with puff sleeves, button front and gathered skirt", {"closure": "front_buttons", "skirt": "gathered"}),
        ("a moderately flared A-line dress", {"skirt": "a_line"}),
    ],
)
def test_descriptions_are_read_as_features(text: str, expected: dict[str, str]) -> None:
    d = read_design(text)
    assert d is not None and all(getattr(d, k) == v for k, v in expected.items())


def test_no_body_named_is_not_a_design() -> None:
    assert read_design("with puff sleeves and pockets") is None
