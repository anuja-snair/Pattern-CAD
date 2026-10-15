"""SPIKE-003: prompt (+ image) → garment draft, measurements and questions."""

from __future__ import annotations

import dataclasses
import json
import pathlib
import uuid

import pytest
from pattern_ai.garment_intake import (
    CatalogueError,
    GarmentDraft,
    ImageInput,
    describe_from_golden,
    intake_garment_request,
    load_catalogue,
)
from pattern_ai.gateway import Gateway
from pattern_ai.providers import MockProvider, ProviderInfo

from .conftest import POLICY

DRAFTS = pathlib.Path(__file__).resolve().parents[3] / "fixtures" / "drafts"
TENANT = uuid.UUID("6184b2d1-f5de-5035-8bcc-e8e03a156aba")


@pytest.fixture
def catalogue() -> list[GarmentDraft]:
    return load_catalogue(DRAFTS, describe_from_golden)


def gw(**info_overrides: object) -> Gateway:
    from pattern_ai.mock_handlers import HANDLERS

    p = MockProvider(handlers=dict(HANDLERS))
    if info_overrides:
        p.info = dataclasses.replace(p.info, **info_overrides)  # type: ignore[arg-type]
    return Gateway([p])


def run(  # type: ignore[no-untyped-def]
    text: str,
    catalogue: list[GarmentDraft],
    image: ImageInput | None = None,
    g: Gateway | None = None,
    policy=POLICY,
):
    return intake_garment_request(
        g or gw(), tenant_id=TENANT, policy=policy, text=text, catalogue=catalogue, image=image
    )


def test_catalogue_cross_checks_manifests_with_the_kernel_description(catalogue: list[GarmentDraft]) -> None:
    ids = {g.draft_id for g in catalogue}
    assert ids == {
        "zarapkar_pleated_pants",
        "zarapkar_four_gore_skirt",
        "zarapkar_plain_skirt",
        "zarapkar_umbrella_skirt",
        "zarapkar_flared_skirt",
        "zarapkar_saree_petticoat",
        "zarapkar_punjabi_kameez",
        "zarapkar_chudidar",
        "zarapkar_plain_salwar",
        "zarapkar_nehru_shirt",
        "zarapkar_kalidar_kurta",
        "zarapkar_half_open_shirt",
        "zarapkar_plain_blouse",
        "zarapkar_choli_blouse",
        "zarapkar_saree_blouse",
        "zarapkar_high_neck_blouse",
        "zarapkar_pyjama",
        "zarapkar_a_line_frock",
        "zarapkar_katori_blouse",
        "zarapkar_plain_frock",
        "zarapkar_plain_knicker",
        "zarapkar_boys_shorts",
        "zarapkar_pleated_skirt_1",
        "zarapkar_pleated_skirt_2",
        "zarapkar_baby_skirt",
        "zarapkar_umbrella_frock",
        "zarapkar_flared_frock",
        "zarapkar_frilled_frock",
        "zarapkar_baby_frock",
        "zarapkar_summer_frock",
        "zarapkar_frock_petticoat",
        "zarapkar_school_uniform",
        "zarapkar_skirt_blouse",
        "zarapkar_raglan_blouse",
        "zarapkar_katori_blouse_2",
        "zarapkar_nightie",
        "zarapkar_house_coat",
        "zarapkar_ladies_shirt",
        "zarapkar_maxi",
        "zarapkar_kitchen_apron",
        "zarapkar_cape",
        "zarapkar_fit_knicker",
        "zarapkar_modern_salwar",
        "zarapkar_broad_shorts",
        "zarapkar_skirt_shorts",
        "zarapkar_pants_extra_pleats",
        "zarapkar_elephant_pants",
        "zarapkar_jeans",
        "zarapkar_corpulent_pants",
        "zarapkar_ladies_pants",
        "zarapkar_ladies_pants_2_pleats",
        "zarapkar_ladies_flared_pants",
        "zarapkar_harem_pants",
        "zarapkar_full_open_shirt",
        "zarapkar_manila_shirt",
        "zarapkar_safari_shirt",
        "zarapkar_t_shirt",
        "zarapkar_boys_plain_shirt",
        "zarapkar_night_shirt",
        "zarapkar_nehru_jacket",
        "zarapkar_sb_waistcoat",
        "zarapkar_sb_coat",
        "zarapkar_jodhpur_coat",
        "zarapkar_corpulent_coat",
        "zarapkar_db_coat",
        "zarapkar_dressing_gown",
        "design_tie_front_choli_shirt_dress",
    }
    pants = next(g for g in catalogue if g.draft_id == "zarapkar_pleated_pants")
    # Ranges come from the draft (via the kernel description), never the manifest.
    assert {p.code: p.range_mm for p in pants.parameters}["hem_inturn"] == (50.0, 90.0)
    assert pants.status == "internal_prototype"


def test_catalogue_rejects_a_manifest_that_drifts_from_its_draft(tmp_path: pathlib.Path) -> None:
    src = DRAFTS / "zarapkar_four_gore_skirt"
    dst = tmp_path / "skirt"
    dst.mkdir()
    for f in src.glob("*"):
        if f.is_file():
            (dst / f.name).write_bytes(f.read_bytes())
    (dst / "expected").mkdir()
    (dst / "expected" / "description.json").write_bytes((src / "expected" / "description.json").read_bytes())
    m = json.loads((dst / "garment.json").read_text())
    m["measurements"] = m["measurements"][:-1]
    (dst / "garment.json").write_text(json.dumps(m))
    with pytest.raises(CatalogueError, match="measurements differ"):
        load_catalogue(tmp_path, describe_from_golden)


def test_prompt_with_everything_is_ready_to_confirm(catalogue: list[GarmentDraft]) -> None:
    text = (
        "Please make a four gore skirt. Waist 60 cm, full length 50 cm, seat 92 cm, "
        "belt width 4 cm and belt overlap 4.5 cm."
    )
    out = run(text, catalogue)
    assert out.status == "ready_to_confirm", out.questions
    assert out.draft is not None and out.draft.draft_id == "zarapkar_four_gore_skirt"
    got = {m["code"]: m["value_mm"] for m in out.measurements}
    assert got == {"waist": 600.0, "full_length": 500.0, "seat": 920.0, "belt_width": 40.0}
    assert {p["code"]: p["value_mm"] for p in out.parameters} == {"belt_extension": 45.0}
    assert all(m["status"] == "unconfirmed" and m["evidence"].lower() in text.lower() for m in out.measurements)


def test_missing_values_become_questions_and_are_never_invented(catalogue: list[GarmentDraft]) -> None:
    out = run("I want pleated trousers, waist 76 cm and seat 92 cm", catalogue)
    assert out.status == "needs_information"
    assert out.draft is not None and out.draft.draft_id == "zarapkar_pleated_pants"
    assert {m["code"] for m in out.measurements} == {"waist", "seat"}
    missing = {m["code"] for m in out.missing_measurements}
    assert missing == {"full_length", "inside_leg", "bottom", "belt_width"}
    assert {p["code"] for p in out.missing_parameters} == {"back_fork_extension", "back_rise_extension", "hem_inturn"}
    assert any("inside leg" in q.lower() for q in out.questions)
    # Parameter questions state the draft's own range.
    assert any("5–9 cm" in q for q in out.questions)


def test_parameter_outside_the_drafts_range_is_re_asked(catalogue: list[GarmentDraft]) -> None:
    out = run("four gore skirt, belt overlap 9 cm", catalogue)
    assert out.parameters == []
    assert any("between 4 and 5 cm" in q for q in out.questions)


def test_contradictory_values_are_reported_not_resolved(catalogue: list[GarmentDraft]) -> None:
    from pattern_ai.garment_intake import garment_intake_handler

    def two_waists(req):  # type: ignore[no-untyped-def]
        r = garment_intake_handler(req)
        r["measurements"] += [{"code": "waist", "value": 62.0, "unit": "cm", "evidence": "waist 62 cm"}]
        return r

    g = Gateway([MockProvider(handlers={"garment_intake": two_waists})])
    out = run("gored skirt with waist 60 cm (or maybe waist 62 cm)", catalogue, g=g)
    assert "waist" not in {m["code"] for m in out.measurements}
    assert any("more than once" in q for q in out.questions)


def test_unknown_or_ambiguous_garment_asks_which(catalogue: list[GarmentDraft]) -> None:
    out = run("make me a nice dress", catalogue)
    assert out.status == "needs_garment" and out.draft is None
    assert "Pleated pants" in out.questions[0] and "Four gore skirt" in out.questions[0]


def test_model_inventing_a_value_or_draft_is_refused() -> None:
    cat = load_catalogue(DRAFTS, describe_from_golden)

    def liar(req):  # type: ignore[no-untyped-def]
        return {
            "draft_id": "zarapkar_four_gore_skirt",
            "style_notes": [],
            "measurements": [{"code": "waist", "value": 70, "unit": "cm", "evidence": "waist 70 cm"}],
            "parameters": [],
            "questions": [],
        }

    out = run("four gore skirt please", cat, g=Gateway([MockProvider(handlers={"garment_intake": liar})]))
    assert out.status == "rejected"

    def other_draft(req):  # type: ignore[no-untyped-def]
        return {"draft_id": "invented_dress", "style_notes": [], "measurements": [], "parameters": [], "questions": []}

    out = run("dress", cat, g=Gateway([MockProvider(handlers={"garment_intake": other_draft})]))
    assert out.status == "rejected"


def test_images_never_supply_measurements_and_need_consent_and_a_vision_provider(catalogue: list[GarmentDraft]) -> None:
    img = ImageInput("image/png", "iVBORw0KGgo=", 8)
    # No consent → not analysed, text still processed.
    out = run("four gore skirt, waist 60 cm", catalogue, image=img)
    assert out.image["received"] and not out.image["analysed"] and "not enabled" in out.image["note"]
    assert out.draft is not None and out.draft.draft_id == "zarapkar_four_gore_skirt"
    # Consent but text-only provider → not analysed.
    consented = dataclasses.replace(POLICY, image_consent=True)
    out = run("four gore skirt", catalogue, image=img, policy=consented)
    assert not out.image["analysed"] and "no image-capable" in out.image["note"]
    # Consent + vision provider → analysed for style only.
    vision = gw(modalities=frozenset({"text", "image"}))
    out = run("four gore skirt", catalogue, image=img, g=vision, policy=consented)
    assert out.image["analysed"] and "never taken from images" in out.image["note"]
    assert "body_image" in out.record.data_classes  # type: ignore[union-attr]
    # Wrong type / too large → rejected.
    assert run("skirt", catalogue, image=ImageInput("image/gif", "", 1)).status == "rejected"
    assert run("skirt", catalogue, image=ImageInput("image/png", "", 6 * 1024 * 1024)).status == "rejected"


def test_text_budget(catalogue: list[GarmentDraft]) -> None:
    assert run("x" * 8001, catalogue).status == "rejected"


def test_provider_info_is_unchanged_by_default() -> None:
    assert isinstance(MockProvider().info, ProviderInfo)
