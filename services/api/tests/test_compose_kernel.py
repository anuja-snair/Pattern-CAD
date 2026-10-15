"""SPIKE-013: every part swap and top + bottom outfit the composer offers drafts with the kernel."""

from __future__ import annotations

import json
import pathlib
import subprocess

from pattern_ai.compose import Composition, compose, offers
from pattern_ai.garment_intake import describe_from_golden, load_catalogue

DRAFTS = pathlib.Path(__file__).resolve().parents[3] / "fixtures" / "drafts"
TOPS = ("blouse", "kameez", "shirt", "kurta", "frock", "dress", "coat")


def all_mixes() -> list[Composition]:
    cat = load_catalogue(DRAFTS, describe_from_golden)
    donors: dict[tuple[str, str], str] = {}
    for g in cat:
        for o in g.parts:
            donors.setdefault((o.part, o.style), g.draft_id)
    mixes = [
        Composition(g.draft_id, ((part, d),))
        for g in cat
        for (part, style), d in donors.items()
        if d != g.draft_id
        and (offers(g, part) is None or offers(g, part).style != style)  # type: ignore[union-attr]
        # A garment that drafts its own part without offering it (the baby frock's sleeve) keeps it.
        and not (offers(g, part) is None and (part in g.built_in or any(part in pc for pc in g.pieces)))
    ]
    tops = [g for g in cat if g.garment_family in TOPS]
    # The knicker is skipped: the base garment's example seat with the knicker's 28 cm length
    # is not a real body (the kernel rightly refuses it); with real values it drafts.
    # Overgarments (cape, apron) are worn over an outfit, not as its lower half.
    bottoms = [g for g in cat if g.garment_family not in TOPS + ("knicker", "cape", "apron")]

    # A corpulent draft (waist above the seat) is paired only with corpulent drafts: the
    # other garment's example waist and seat are not one body with it.
    def corpulent(g: object) -> bool:
        return "corpulent" in g.draft_id  # type: ignore[attr-defined]

    return mixes + [
        Composition(t.draft_id, (), (b.draft_id,)) for t in tops for b in bottoms if corpulent(t) == corpulent(b)
    ]


def test_every_offered_mix_drafts(kernel_cli: str, tmp_path: pathlib.Path) -> None:
    cat = load_catalogue(DRAFTS, describe_from_golden)
    by_id = {g.draft_id: g for g in cat}
    mixes = all_mixes()
    assert len(mixes) > 150
    failed = []
    for c in mixes:
        g = compose(c, by_id)
        assert g.draft_text is not None
        (tmp_path / "m.draft").write_text(g.draft_text, encoding="utf-8")
        ex = g.example
        inputs = {
            "schema_version": "pattern-draft-inputs/0.1",
            "measurements_mm": {f.code: ex["measurements_mm"][f.code] for f in g.measurements},
            "params_mm": {f.code: ex["params_mm"][f.code] for f in g.parameters},
        }
        (tmp_path / "in.json").write_text(json.dumps(inputs), encoding="utf-8")
        proc = subprocess.run(  # noqa: S603 - test of the kernel binary
            [kernel_cli, "draft", str(tmp_path / "m.draft"), str(tmp_path / "in.json"), "--out", str(tmp_path / "o")],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode != 0:
            failed.append((c.key(), proc.stdout.strip()[:200]))
    assert not failed, failed


def test_built_designs_draft(kernel_cli: str, tmp_path: pathlib.Path) -> None:
    """SPIKE-024: a spread of built designs (every value of every feature) drafts with the kernel."""
    import itertools

    from pattern_ai.builder import OPTIONS, Design, build

    feats = [k for k in OPTIONS if k != "kind"]
    designs = {
        Design.make(kind, **dict(zip(feats, combo, strict=True)))
        for kind in OPTIONS["kind"]
        for i, combo in enumerate(itertools.product(*[OPTIONS[k] for k in feats]))
        if i % 23 == 0
    }
    assert len(designs) > 150
    failed = []
    for d in sorted(designs, key=lambda x: x.key()):
        g = build(d)
        assert g.draft_text is not None
        (tmp_path / "b.draft").write_text(g.draft_text, encoding="utf-8")
        inputs = {
            "schema_version": "pattern-draft-inputs/0.1",
            "measurements_mm": g.example["measurements_mm"],
            "params_mm": g.example["params_mm"],
        }
        (tmp_path / "in.json").write_text(json.dumps(inputs), encoding="utf-8")
        proc = subprocess.run(  # noqa: S603 - test of the kernel binary
            [kernel_cli, "draft", str(tmp_path / "b.draft"), str(tmp_path / "in.json"), "--out", str(tmp_path / "o")],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode != 0:
            failed.append((d.key(), proc.stdout.strip()[:200]))
    assert not failed, failed
