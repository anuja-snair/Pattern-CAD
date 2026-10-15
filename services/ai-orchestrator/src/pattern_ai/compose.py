"""Mixing catalogue drafts into new garments (SPIKE-013).

A person may ask for a garment that is not in the catalogue as such but can be
made from drafts that are: a *variety* (one garment with a part taken from
another — "saree blouse with full sleeves", "kurta with a Nehru collar",
"A-line frock with sleeves") or an *outfit* (several garments made together —
"salwar kameez", "kurta pyjama", "lehenga choli").

Mixing works on the draft **text**, never on geometry: the composer copies the
base draft, removes the pieces of a swapped part, appends the donor's pieces
for that part together with exactly the points, lets and parameters they
depend on (renamed so nothing clashes), and lets the kernel draft the result
through the same gates as any catalogue draft. Nothing is invented: every
statement comes from a signed-off draft, and the joins a pattern maker must
check (e.g. sleeve head against armhole) are listed with the result.

Composition keys are canonical strings, e.g.::

    mix:zarapkar_saree_blouse;sleeve=zarapkar_nehru_shirt
    mix:zarapkar_punjabi_kameez,zarapkar_plain_salwar
"""

from __future__ import annotations

import hashlib
import re
from collections.abc import Iterable
from dataclasses import dataclass, field, replace
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from .garment_intake import Field, GarmentDraft, PointLabel

PARTS = ("sleeve", "collar", "pocket")
# Body measurements that mean the same thing for every garment of one person.
SHARED_BODY = frozenset({"chest", "waist", "seat", "neck", "shoulder"})
MAX_OUTFIT = 3
KEY_PREFIX = "mix:"
_KEY = re.compile(
    r"^mix:[a-z][a-z0-9_]{0,63}(;(sleeve|collar|pocket)=[a-z][a-z0-9_]{0,63}){0,3}(,[a-z][a-z0-9_]{0,63}){0,2}$"
)

# Joins a pattern maker must check when a part is swapped in.
_CHECKS = {
    "sleeve": "Check the sleeve head against the armhole: the crown should be 2.5 to 4 cm more (p. 45).",
    "collar": "Check the collar's neck edge against the neckline of the body.",
    "pocket": "Mark the pocket opening on the body (side seam or chest) before cutting; the pocket is drafted alone.",
}

_IDENT = re.compile(r"(?<![A-Za-z0-9_.])[a-z_][a-z0-9_]*")


class ComposeError(ValueError):
    pass


@dataclass(frozen=True)
class PartOffer:
    """A part a draft can lend to other garments (manifest data)."""

    part: str
    style: str
    label: str
    pieces: tuple[str, ...]
    keywords: tuple[str, ...]

    def public(self) -> dict[str, Any]:
        return {"part": self.part, "style": self.style, "label": self.label, "keywords": list(self.keywords)}


@dataclass(frozen=True)
class Composition:
    base: str
    swaps: tuple[tuple[str, str], ...] = ()  # (part, donor draft_id), at most one per part
    outfit: tuple[str, ...] = ()  # further garments made together with the base

    def key(self) -> str:
        s = KEY_PREFIX + self.base
        s += "".join(f";{p}={d}" for p, d in sorted(self.swaps))
        s += "".join(f",{g}" for g in self.outfit)
        return s

    @staticmethod
    def parse(key: str) -> Composition:
        if not _KEY.match(key):
            raise ComposeError("not a valid mix key")
        head, *others = key[len(KEY_PREFIX) :].split(",")
        base, *sw = head.split(";")
        swaps = tuple(tuple(s.split("=", 1)) for s in sw)
        return Composition(base, tuple(sorted(swaps)), tuple(others))  # type: ignore[arg-type]


def is_mix(draft_id: str) -> bool:
    return draft_id.startswith(KEY_PREFIX)


# ------------------------------------------------------------------ draft text


@dataclass
class _Stmt:
    kind: str  # input | param | let | point | piece | measure
    name: str
    text: str  # the statement (a piece is its whole block)
    refs: set[str] = field(default_factory=set)
    piece: str = ""  # measure: the piece it measures


def _idents(text: str) -> set[str]:
    out: set[str] = set()
    for line in text.splitlines():
        line = line.split("#", 1)[0]
        line = re.sub(r'"[^"]*"', '""', line)
        out.update(_IDENT.findall(line))
    return out


def _parse(text: str) -> tuple[list[str], list[_Stmt]]:
    """Header lines (draft/garment/status/source) and the statements in order."""
    header: list[str] = []
    stmts: list[_Stmt] = []
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        raw = lines[i]
        line = raw.split("#", 1)[0].rstrip() if not raw.lstrip().startswith("source") else raw.rstrip()
        i += 1
        if not line.strip():
            continue
        word = line.split()[0]
        if word in ("draft", "garment", "status", "source"):
            header.append(line)
        elif word in ("input", "param", "let", "point"):
            name = line.split()[1]
            rhs = line.split("=", 1)[1] if word in ("let", "point") else " ".join(line.split()[2:])
            stmts.append(_Stmt(word, name, line, _idents(rhs)))
        elif word == "piece":
            block = [line]
            while i < len(lines):
                ln = lines[i].split("#", 1)[0].rstrip()
                i += 1
                if ln.strip():
                    block.append(ln)
                if ln.strip() == "end":
                    break
            body = "\n".join(block)
            stmts.append(_Stmt("piece", line.split()[1], body, _idents("\n".join(block[1:]))))
        elif word == "measure":
            parts = line.split()
            stmts.append(_Stmt("measure", parts[1], line, set(parts[3:5]), piece=parts[2]))
        else:
            raise ComposeError(f"unexpected statement in draft: {word}")
    return header, stmts


_LOCAL_CODE = ("mark", "internal", "dart", "notch")


def _rename(text: str, mapping: dict[str, str], pieces: dict[str, str]) -> str:
    """Rename defined names (points, lets, parameters, inputs) and piece/measure codes,
    position-aware so statement keywords ("back", "dart", ...) are never touched."""

    def sub_line(line: str) -> str:
        code, sep, comment = line.partition("#")
        segs = re.split(r'("[^"]*")', code)
        out: list[str] = []
        pos = 0  # identifier position in the line
        first = ""
        for seg in segs:
            if seg.startswith('"'):
                out.append(seg)
                continue

            def one(m: re.Match[str]) -> str:
                nonlocal pos, first
                tok = m.group(0)
                i = pos
                pos += 1
                if i == 0:
                    first = tok
                    return tok
                if first == "piece" and i == 1:
                    return pieces.get(tok, tok)
                if first == "measure" and i in (1, 2):
                    return pieces.get(tok, tok) if i == 2 else mapping.get(tok, prefix_measure(tok))
                if first in _LOCAL_CODE and i == 1:
                    return tok
                return mapping.get(tok, tok)

            out.append(_IDENT.sub(one, seg))
        return "".join(out) + (sep + comment if sep else "")

    def prefix_measure(tok: str) -> str:
        return pieces.get("__measure_prefix__", "") + tok

    return "\n".join(sub_line(ln) for ln in text.splitlines())


def _closure(stmts: list[_Stmt], roots: Iterable[str]) -> set[str]:
    defs = {s.name: s for s in stmts if s.kind in ("input", "param", "let", "point")}
    need: set[str] = set()
    todo = [r for r in roots if r in defs]
    while todo:
        n = todo.pop()
        if n in need:
            continue
        need.add(n)
        todo.extend(r for r in defs[n].refs if r in defs and r not in need)
    return need


def _short(g: GarmentDraft) -> str:
    """'Umbrella (full circle) skirt with waistbelt' -> 'Umbrella skirt'."""
    name = re.split(r" with | tied | for ", g.display_name)[0]
    return re.sub(r"\s*\([^)]*\)", "", name).strip()


# ------------------------------------------------------------------ compose


@dataclass
class _Piecework:
    """What one component contributes to the composite."""

    stmts: list[_Stmt]
    prefix: str
    mapping: dict[str, str]  # points, lets, parameters, inputs
    pieces: dict[str, str] = field(default_factory=dict)  # piece codes (+ measure prefix)


def offers(g: GarmentDraft, part: str) -> PartOffer | None:
    return next((o for o in g.parts if o.part == part), None)


def validate(comp: Composition, by_id: dict[str, GarmentDraft]) -> list[str]:
    errs: list[str] = []
    if comp.base not in by_id:
        return [f"'{comp.base}' is not an installed draft"]
    parts = [p for p, _ in comp.swaps]
    if len(set(parts)) != len(parts):
        errs.append("a part can be swapped only once")
    for part, donor in comp.swaps:
        if part not in PARTS:
            errs.append(f"'{part}' is not a part that can be mixed")
        elif donor not in by_id:
            errs.append(f"'{donor}' is not an installed draft")
        elif offers(by_id[donor], part) is None:
            errs.append(f"{by_id[donor].display_name} has no {part} to lend")
        elif offers(by_id[comp.base], part) is None and (
            part in by_id[comp.base].built_in or any(part in pc for pc in by_id[comp.base].pieces)
        ):
            errs.append(f"{by_id[comp.base].display_name} drafts its own {part}, which cannot be swapped")
    if len(comp.outfit) >= MAX_OUTFIT or len(set(comp.outfit)) != len(comp.outfit) or comp.base in comp.outfit:
        errs.append(f"an outfit has at most {MAX_OUTFIT} different garments")
    for g in comp.outfit:
        if g not in by_id:
            errs.append(f"'{g}' is not an installed draft")
    if not comp.swaps and not comp.outfit:
        errs.append("a mix needs a part to swap or a garment to add")
    return errs


def compose(comp: Composition, by_id: dict[str, GarmentDraft]) -> GarmentDraft:
    """The composite as a catalogue entry (with its draft text), or ComposeError."""
    from .garment_intake import Field, PointLabel  # local: avoid an import cycle

    errs = validate(comp, by_id)
    if errs:
        raise ComposeError("; ".join(errs))
    base = by_id[comp.base]
    _, base_stmts = _parse(base.draft_path.read_text(encoding="utf-8"))

    measurements: list[Field] = list(base.measurements)
    parameters: list[Field] = list(base.parameters)
    have_inputs = {m.code for m in base.measurements}
    field_map: dict[tuple[str, str], str] = {(base.draft_id, m.code): m.code for m in base.measurements}
    field_map.update({(base.draft_id, p.code): p.code for p in base.parameters})
    examples_m: dict[str, float] = dict(base.example.get("measurements_mm", {}))
    examples_p: dict[str, float] = dict(base.example.get("params_mm", {}))
    labels: list[PointLabel] = []
    sources = [base.source]
    checks: list[str] = []
    names: list[str] = []
    mixed_from: list[str] = []

    # Base: drop the pieces (and their measures) of every part being swapped in.
    removed: set[str] = set()
    for part, _ in comp.swaps:
        o = offers(base, part)
        if o is not None:
            removed.update(o.pieces)
    base_kept = [s for s in base_stmts if not (s.kind == "piece" and s.name in removed)]
    base_kept = [s for s in base_kept if not (s.kind == "measure" and s.piece in removed)]
    works: list[_Piecework] = [_Piecework([s for s in base_kept if s.kind != "input"], "", {})]

    def add_inputs(g: GarmentDraft, codes: set[str], prefix: str, shared: frozenset[str] | None) -> dict[str, str]:
        """Declare the donor/garment inputs it needs; returns the renames."""
        ren: dict[str, str] = {}
        for f in g.measurements:
            if f.code not in codes:
                continue
            share = shared is None or f.code in shared
            new = f.code if share else prefix + f.code
            if new != f.code:
                ren[f.code] = new
            field_map[(g.draft_id, f.code)] = new
            if new not in have_inputs:
                have_inputs.add(new)
                label = f.label if share else f"{_short(g)} — {f.label.lower()}"
                measurements.append(Field(new, label, f.help))
                v = g.example.get("measurements_mm", {}).get(f.code)
                if v is not None and new not in examples_m:
                    examples_m[new] = v
        return ren

    def add_params(g: GarmentDraft, codes: set[str], prefix: str) -> dict[str, str]:
        ren: dict[str, str] = {}
        for f in g.parameters:
            if f.code not in codes:
                continue
            new = prefix + f.code
            ren[f.code] = new
            field_map[(g.draft_id, f.code)] = new
            parameters.append(Field(new, f"{_short(g)} — {f.label.lower()}", f.help, f.range_mm))
            v = g.example.get("params_mm", {}).get(f.code)
            if v is not None:
                examples_p[new] = v
        return ren

    def take_labels(g: GarmentDraft, mapping: dict[str, str], drawn: set[str], tag: str) -> None:
        for lab in g.points:
            if lab.point in drawn:
                text = f"{tag}: {lab.label}" if tag else lab.label
                labels.append(PointLabel(mapping.get(lab.point, lab.point), text, lab.out))

    # Swapped-in parts.
    for i, (part, donor_id) in enumerate(sorted(comp.swaps)):
        donor = by_id[donor_id]
        o = offers(donor, part)
        assert o is not None
        _, d_stmts = _parse(donor.draft_path.read_text(encoding="utf-8"))
        pieces = [s for s in d_stmts if s.kind == "piece" and s.name in o.pieces]
        if len(pieces) != len(o.pieces):
            raise ComposeError(f"{donor.display_name}: {part} pieces not found in the draft")
        meas = [s for s in d_stmts if s.kind == "measure" and s.piece in o.pieces]
        need = _closure(d_stmts, set().union(*(p.refs for p in pieces), *(m.refs for m in meas)))
        prefix = f"x{i + 1}_"
        defs = [s for s in d_stmts if s.kind in ("let", "point") and s.name in need]
        mapping = {s.name: prefix + s.name for s in defs}
        mapping.update(add_params(donor, {s.name for s in d_stmts if s.kind == "param" and s.name in need}, prefix))
        mapping.update(
            add_inputs(donor, {s.name for s in d_stmts if s.kind == "input" and s.name in need}, prefix, None)
        )
        piece_map = {p.name: prefix + p.name for p in pieces} | {"__measure_prefix__": prefix}
        params = [s for s in d_stmts if s.kind == "param" and s.name in need]
        works.append(_Piecework(params + defs + pieces + meas, prefix, mapping, piece_map))
        drawn = set().union(*(p.refs for p in pieces))
        take_labels(donor, mapping, drawn, "")
        sources.append(donor.source)
        names.append(o.label)
        mixed_from.append(f"{part.capitalize()}: {o.label} from {donor.display_name}")
        checks.append(_CHECKS[part])

    # Whole garments made together (outfit).
    for j, gid in enumerate(comp.outfit):
        g = by_id[gid]
        _, g_stmts = _parse(g.draft_path.read_text(encoding="utf-8"))
        prefix = f"g{j + 1}_"
        mapping = {s.name: prefix + s.name for s in g_stmts if s.kind in ("let", "point")}
        mapping.update(add_params(g, {s.name for s in g_stmts if s.kind == "param"}, prefix))
        mapping.update(add_inputs(g, {s.name for s in g_stmts if s.kind == "input"}, prefix, SHARED_BODY))
        piece_map = {s.name: prefix + s.name for s in g_stmts if s.kind == "piece"} | {"__measure_prefix__": prefix}
        works.append(_Piecework([s for s in g_stmts if s.kind != "input"], prefix, mapping, piece_map))
        drawn = set().union(*(s.refs for s in g_stmts if s.kind == "piece"))
        take_labels(g, mapping, drawn, _short(g))
        sources.append(g.source)
        mixed_from.append(f"Garment: {g.display_name}")
    if comp.outfit:
        checks.append(
            "Each garment is drafted from its own measurements; chest, waist, seat, neck and shoulder are shared."
        )

    # Base labels for points still drawn (a swapped-out part's points are not).
    base_drawn = set().union(*(s.refs for s in base_kept if s.kind == "piece"))
    labels = [lab for lab in base.points if lab.point in base_drawn] + labels
    seen: set[str] = set()
    unique: list[PointLabel] = []
    for lab in labels:
        if lab.label.lower() not in seen:
            seen.add(lab.label.lower())
            unique.append(lab)

    # Assemble: header, every input, then each component's statements in order.
    key = comp.key()
    name = "mix_" + hashlib.sha256(key.encode()).hexdigest()[:12]
    head = [
        "# INTERNAL PROTOTYPE — NOT FOR PRODUCTION OR CUTTING. Composed draft (SPIKE-013):",
        f"# {key}",
        f"draft {name} version 1",
        f"garment {base.garment_family}",
        "status internal_prototype",
        *(f'source "{s}"' for s in sources),
        'source "Composed from catalogue drafts by the pattern composer; joins to be checked by a Pattern SME"',
        "",
    ]
    head += [f"input {m.code}" for m in measurements]
    body: list[str] = []
    for w in works:
        for s in w.stmts:
            body.append(_rename(s.text, w.mapping, w.pieces) if w.prefix else s.text)
    text = "\n".join(head + body) + "\n"

    pieces_out = [s.name for s in base_kept if s.kind == "piece"]
    for w in works[1:]:
        pieces_out += [w.pieces.get(s.name, s.name) for s in w.stmts if s.kind == "piece"]
    display = _short(base) + (" with " + " and ".join(names) if names else "")
    if comp.outfit:
        display += " + " + " + ".join(_short(by_id[g]) for g in comp.outfit)
    desc = "Mixed from catalogue drafts: " + "; ".join([f"Base: {base.display_name}"] + mixed_from) + "."
    return replace(
        base,
        draft_id=key,
        draft_version=1,
        display_name=display,
        description=desc,
        style_keywords=(),
        measurements=tuple(measurements),
        parameters=tuple(parameters),
        pieces=tuple(pieces_out),
        points=tuple(unique),
        source="; ".join(sources),
        draft_text=text,
        parts=(),
        example={"measurements_mm": examples_m, "params_mm": examples_p},
        mixed_from=tuple([f"Base: {base.display_name}"] + mixed_from),
        checks=tuple(checks),
        field_map=tuple(sorted(field_map.items())),
    )


def resolve(draft_id: str, catalogue: list[GarmentDraft]) -> GarmentDraft | None:
    """A catalogue draft or a composite by its mix key (None if neither)."""
    by_id = {g.draft_id: g for g in catalogue}
    from .builder import BuildError, Design, build, is_build  # local: the builder imports intake types

    if is_build(draft_id):
        try:
            return build(Design.parse(draft_id))
        except BuildError:
            return None
    if not is_mix(draft_id):
        return by_id.get(draft_id)
    try:
        return compose(Composition.parse(draft_id), by_id)
    except ComposeError:
        return None
