"""SPIKE-013: mixing catalogue drafts into varieties and outfits."""

from __future__ import annotations

from typing import Any

import pytest
from pattern_ai.compose import ComposeError, Composition, compose, resolve
from pattern_ai.garment_intake import GarmentDraft, describe_from_golden, load_catalogue
from pattern_ai.gateway import Gateway
from pattern_ai.providers import MockProvider

from .test_garment_intake import DRAFTS, run


@pytest.fixture(scope="module")
def catalogue() -> list[GarmentDraft]:
    return load_catalogue(DRAFTS, describe_from_golden)


@pytest.fixture(scope="module")
def by_id(catalogue: list[GarmentDraft]) -> dict[str, GarmentDraft]:
    return {g.draft_id: g for g in catalogue}


def test_keys_are_canonical_and_round_trip() -> None:
    c = Composition("zarapkar_saree_blouse", (("sleeve", "zarapkar_nehru_shirt"),), ("zarapkar_saree_petticoat",))
    assert c.key() == "mix:zarapkar_saree_blouse;sleeve=zarapkar_nehru_shirt,zarapkar_saree_petticoat"
    assert Composition.parse(c.key()) == c
    for bad in ("mix:", "zarapkar_saree_blouse", "mix:x;hood=y", "mix:a,b,c,d", "mix:A"):
        with pytest.raises(ComposeError):
            Composition.parse(bad)


def test_a_swapped_sleeve_replaces_the_base_sleeve(by_id: dict[str, GarmentDraft]) -> None:
    g = compose(Composition("zarapkar_saree_blouse", (("sleeve", "zarapkar_nehru_shirt"),)), by_id)
    assert g.display_name == "Saree blouse with full sleeve"
    assert g.pieces == ("back", "front", "x1_sleeve")
    assert g.draft_text is not None and "piece sleeve " not in g.draft_text and "piece x1_sleeve " in g.draft_text
    # Only what the donor sleeve needs comes along (not the shirt's body or collar).
    assert "x1_p0 " not in g.draft_text and "x1_c0" not in g.draft_text
    assert [p.code for p in g.parameters] == ["centre_dart", "x1_sleeve_inturn"]
    assert g.checks and "sleeve head" in g.checks[0].lower()
    assert g.mixed_from[1].startswith("Sleeve: full sleeve from Nehru shirt")


def test_a_sleeveless_garment_gets_a_sleeve_added(by_id: dict[str, GarmentDraft]) -> None:
    g = compose(Composition("zarapkar_a_line_frock", (("sleeve", "zarapkar_plain_blouse"),)), by_id)
    assert g.pieces == ("front", "back", "x1_sleeve")
    assert {m.code for m in g.measurements} == {
        "chest",
        "full_length",
        "shoulder",
        "sleeve_with_shoulder",
        "sleeve_round",
    }
    assert g.example["measurements_mm"]["sleeve_round"] == 240


def test_an_outfit_shares_body_measures_and_names_garment_specific_ones(by_id: dict[str, GarmentDraft]) -> None:
    g = compose(Composition("zarapkar_kalidar_kurta", (), ("zarapkar_pyjama",)), by_id)
    assert g.display_name == "Kalidar kurta + Pyjama"
    labels = {m.code: m.label for m in g.measurements}
    assert "seat" in labels and labels["g1_full_length"] == "Pyjama — full length"
    assert g.pieces[-2:] == ("g1_front", "g1_back")
    # Statement keywords such as "back" in a mark are never renamed.
    assert g.draft_text is not None and "mark pocket_top g1_p0 back 7.5cm" in g.draft_text
    assert any(lab.label.startswith("Pyjama: ") for lab in g.points)
    assert len({lab.label.lower() for lab in g.points}) == len(g.points)


@pytest.mark.parametrize(
    "comp, problem",
    [
        (Composition("invented", (("sleeve", "zarapkar_nehru_shirt"),)), "not an installed draft"),
        (Composition("zarapkar_saree_blouse", (("collar", "zarapkar_pyjama"),)), "has no collar"),
        (Composition("zarapkar_saree_blouse", (("hood", "zarapkar_nehru_shirt"),)), "can be mixed"),
        (Composition("zarapkar_saree_blouse", (), ("zarapkar_saree_blouse",)), "outfit"),
        (Composition("zarapkar_saree_blouse"), "needs a part"),
        (Composition("zarapkar_baby_frock", (("sleeve", "zarapkar_choli_blouse"),)), "drafts its own sleeve"),
    ],
)
def test_invalid_mixes_are_refused(by_id: dict[str, GarmentDraft], comp: Composition, problem: str) -> None:
    with pytest.raises(ComposeError, match=problem):
        compose(comp, by_id)


def test_resolve_accepts_catalogue_ids_and_mix_keys(catalogue: list[GarmentDraft]) -> None:
    assert resolve("zarapkar_pyjama", catalogue) is not None
    mixed = resolve("mix:zarapkar_punjabi_kameez,zarapkar_plain_salwar", catalogue)
    assert mixed is not None and mixed.display_name == "Punjabi kameez + Plain salwar"
    assert resolve("mix:zarapkar_punjabi_kameez;collar=zarapkar_pyjama", catalogue) is None
    assert resolve("nothing", catalogue) is None


@pytest.mark.parametrize(
    "text, expected",
    [
        ("salwar kameez", "mix:zarapkar_punjabi_kameez,zarapkar_plain_salwar"),
        ("punjabi suit", "mix:zarapkar_punjabi_kameez,zarapkar_plain_salwar"),
        ("kurta pyjama", "mix:zarapkar_kalidar_kurta,zarapkar_pyjama"),
        ("lehenga choli", "mix:zarapkar_choli_blouse,zarapkar_umbrella_skirt"),
        ("kurta with nehru collar", "mix:zarapkar_kalidar_kurta;collar=zarapkar_nehru_shirt"),
        ("a-line frock with sleeves", "mix:zarapkar_a_line_frock;sleeve=zarapkar_choli_blouse"),
        ("saree blouse with full sleeves", "mix:zarapkar_saree_blouse;sleeve=zarapkar_half_open_shirt"),
        # Catalogue garments are still chosen directly.
        ("chudidar pyjama", "zarapkar_chudidar"),
        ("a-line frock", "zarapkar_a_line_frock"),
        ("nehru shirt with stand collar", "zarapkar_nehru_shirt"),
        ("half pants", "zarapkar_boys_shorts"),
        # A garment with its own sleeve keeps it; nested keywords count once.
        ("baby frock with yoke and puff sleeves", "zarapkar_baby_frock"),
        ("girls frock with frills", "zarapkar_frilled_frock"),
        ("school uniform with pleated skirt", "zarapkar_school_uniform"),
        # A garment keeps the collar it drafts itself; its puff sleeve can be lent.
        ("tie-front choli shirt dress with a small shirt collar", "design_tie_front_choli_shirt_dress"),
        ("saree blouse with puff sleeves", "mix:zarapkar_saree_blouse;sleeve=design_tie_front_choli_shirt_dress"),
    ],
)
def test_descriptions_become_catalogue_or_mixed_garments(
    catalogue: list[GarmentDraft], text: str, expected: str
) -> None:
    out = run(text, catalogue)
    assert out.draft is not None and out.draft.draft_id == expected, out.questions


def test_values_of_a_mixed_garment_are_read_and_mapped(catalogue: list[GarmentDraft]) -> None:
    out = run("salwar kameez: chest 80 cm, seat 86 cm, sleeve round 24 cm", catalogue)
    got = {m["code"]: m["value_mm"] for m in out.measurements}
    assert got == {"chest": 800, "seat": 860, "sleeve_round": 240}
    # Garment-specific measurements are asked for each garment.
    assert any("plain salwar — full length" in q.lower() for q in out.questions)


def test_a_model_inventing_a_mix_is_refused(catalogue: list[GarmentDraft]) -> None:
    def answer(composition: dict[str, Any]) -> Gateway:
        def handler(req):  # type: ignore[no-untyped-def]
            return {
                "draft_id": composition["base"],
                "composition": composition,
                "style_notes": [],
                "measurements": [],
                "parameters": [],
                "questions": [],
            }

        return Gateway([MockProvider(handlers={"garment_intake": handler})])

    bad = [
        {"base": "zarapkar_saree_blouse", "swaps": [{"part": "collar", "from": "zarapkar_pyjama"}], "with": []},
        {"base": "zarapkar_saree_blouse", "swaps": [], "with": ["invented_lehenga"]},
        {"base": "zarapkar_saree_blouse", "swaps": [{"part": "sleeve", "from": "invented"}], "with": []},
    ]
    for comp in bad:
        assert run("blouse", catalogue, g=answer(comp)).status == "rejected"
    ok = {"base": "zarapkar_saree_blouse", "swaps": [{"part": "sleeve", "from": "zarapkar_nehru_shirt"}], "with": []}
    out = run("blouse", catalogue, g=answer(ok))
    assert out.draft is not None and out.draft.draft_id == "mix:zarapkar_saree_blouse;sleeve=zarapkar_nehru_shirt"


STRAIGHT_KURTA = (
    "Women's straight-cut kurta, not a Kalidar kurta. Front and back bodice panels with straight side seams, a "
    "round neckline, three-quarter straight sleeves, side slits starting 20 cm above the hem, and one side pocket. "
    "Knee-length, 100 cm from the shoulder point. Bust 90 cm, waist 78 cm, hip 98 cm, shoulder 36 cm, and sleeve "
    "length 42 cm. Relaxed fit with moderate wearing ease. Do not add flared kali panels or gussets unless required "
    "by the construction."
)


def test_a_detailed_description_with_negations_and_other_words(catalogue: list[GarmentDraft]) -> None:
    """Product Owner's example (2026-10-14): what is ruled out is not chosen; bust/hip/length are read."""
    out = run(STRAIGHT_KURTA, catalogue)
    assert out.draft is not None and out.draft.draft_id == "mix:zarapkar_punjabi_kameez;pocket=zarapkar_nehru_shirt"
    got = {m["code"]: m["value_mm"] for m in out.measurements}
    assert got == {"chest": 900, "seat": 980, "full_length": 1000, "shoulder": 360, "sleeve_length": 420}
    # The book's shoulder is half the width: 36 cm is queried, not silently halved.
    assert any("full shoulder width" in i for i in out.issues)
    assert any("enter 18 cm" in q for q in out.questions)


@pytest.mark.parametrize(
    "text, expected",
    [
        ("a skirt, not a flared skirt", None),
        ("kurta, do not add a nehru collar", "zarapkar_kalidar_kurta"),
        ("saree blouse without sleeves changes, chest 87 cm", "zarapkar_saree_blouse"),
    ],
)
def test_what_is_ruled_out_is_not_used(catalogue: list[GarmentDraft], text: str, expected: str | None) -> None:
    out = run(text, catalogue)
    assert (out.draft.draft_id if out.draft else None) == expected
