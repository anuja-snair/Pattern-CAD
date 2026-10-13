"""SPIKE-006: chat instruction → proposed pattern edits (nothing applied, nothing invented)."""

from __future__ import annotations

import pathlib
import uuid

import pytest
from pattern_ai.garment_intake import CatalogueError, GarmentDraft, describe_from_golden, load_catalogue
from pattern_ai.gateway import Gateway
from pattern_ai.mock_handlers import HANDLERS
from pattern_ai.pattern_edit import propose_pattern_edits
from pattern_ai.providers import MockProvider

from .conftest import POLICY

DRAFTS = pathlib.Path(__file__).resolve().parents[3] / "fixtures" / "drafts"
TENANT = uuid.UUID("6184b2d1-f5de-5035-8bcc-e8e03a156aba")
CURRENT = {"waist": 660.0, "full_length": 500.0, "seat": 920.0, "belt_width": 40.0, "belt_extension": 50.0}


@pytest.fixture
def skirt() -> GarmentDraft:
    return next(g for g in load_catalogue(DRAFTS, describe_from_golden) if g.draft_id == "zarapkar_four_gore_skirt")


def ask(skirt: GarmentDraft, text: str):  # type: ignore[no-untyped-def]
    gw = Gateway([MockProvider(handlers=dict(HANDLERS))])
    return propose_pattern_edits(gw, tenant_id=TENANT, policy=POLICY, text=text, draft=skirt, current_mm=CURRENT)


@pytest.mark.parametrize(
    ("text", "point", "dx", "dy"),
    [
        ("let out the side hem 1 cm", "p5", -10.0, 0.0),  # side points move out to the left
        ("take in the side waist by 0.5 cm", "p3", 5.0, 0.0),
        ("move centre hem down 2 cm", "p2", 0.0, -20.0),
        ("lengthen the centre hem 15 mm", "p2", 0.0, -15.0),
        ("raise the centre waist 1cm", "p1", 0.0, 10.0),
        ("move the dart point up 1 cm", "p8t", 0.0, 10.0),
    ],
)
def test_point_moves(skirt: GarmentDraft, text: str, point: str, dx: float, dy: float) -> None:
    out = ask(skirt, text)
    assert out.status == "proposed", out
    (p,) = out.proposals
    assert (p["kind"], p["point"], p["dx_mm"], p["dy_mm"]) == ("move_point", point, dx, dy)


def test_values_and_length_and_undo(skirt: GarmentDraft) -> None:
    out = ask(skirt, "Make the waist 70 cm. Increase full length by 2 cm; undo")
    kinds = [(p["kind"], p.get("code"), p.get("value_mm")) for p in out.proposals]
    assert kinds == [("set_value", "waist", 700.0), ("set_value", "full_length", 520.0), ("undo", None, None)]
    out = ask(skirt, "shorten it by 3 cm")
    assert [(p["code"], p["value_mm"]) for p in out.proposals] == [("full_length", 470.0)]


def test_ranges_limits_and_unclear_requests(skirt: GarmentDraft) -> None:
    out = ask(skirt, "set belt overlap to 9 cm")  # declared range 4-5 cm
    assert not out.proposals and "outside this draft's range" in out.issues[0]
    out = ask(skirt, "let out the side hem 40 cm")
    assert not out.proposals and "more than" in out.issues[0]
    out = ask(skirt, "make it prettier")
    assert out.status == "needs_information" and "Try" in out.questions[0]


def test_manifest_point_labels_are_checked(tmp_path: pathlib.Path) -> None:
    import json
    import shutil

    src = DRAFTS / "zarapkar_four_gore_skirt"
    dst = tmp_path / "x"
    shutil.copytree(src, dst)
    m = json.loads((dst / "garment.json").read_text())
    m["points"][0]["point"] = "nope"
    (dst / "garment.json").write_text(json.dumps(m))
    with pytest.raises(CatalogueError, match="nope"):
        load_catalogue(tmp_path, describe_from_golden)
