"""Building new garment designs from drafting blocks (SPIKE-024).

The catalogue covers garments from the book, and the composer mixes them
("saree blouse with full sleeves", "salwar kameez"). A person may also describe
a design the book does not have at all — "a fitted choli bodice with a shirt
collar, puff sleeves, front ties and an A-line skirt". The builder makes such a
design from *features*, each drafted by a block taken from the book:

* body: a dress (bodice to the natural waist + a skirt) or a top (to the hip)
* fit: fitted (bust and waist darts, choli bodice pp. 87-89) or relaxed
* neckline: round, high (shirt collar), V or square
* collar: none, shirt collar (fall + stand) or stand (mandarin) collar
* sleeve: none, cap, short, elbow, three-quarter, full, bell or puff (p. 51),
  with an optional cuff (sleeve band p. 50)
* closure: back zip, side zip, front buttons, front ties or none (pull-on)
* skirt (dress): A-line, half circle, full circle or gathered
* side-seam pockets (dress)

A design is a canonical key, e.g.::

    build:dress;fit=fitted;neck=high;collar=shirt;sleeve=puff;cuff=yes;closure=front_ties;skirt=a_line;pockets=yes

and the builder writes the draft text from it. The kernel drafts it through the
same gates as every catalogue draft; the design is an internal prototype that a
pattern maker reviews (the joins it relies on are listed with it).
"""

from __future__ import annotations

import pathlib
import re
from dataclasses import dataclass
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .garment_intake import GarmentDraft

KEY_PREFIX = "build:"

OPTIONS: dict[str, tuple[str, ...]] = {
    "kind": ("dress", "top"),
    "fit": ("fitted", "relaxed"),
    "neck": ("round", "high", "v", "square"),
    "collar": ("none", "shirt", "stand"),
    "sleeve": ("none", "cap", "short", "elbow", "three_quarter", "full", "bell", "puff"),
    "cuff": ("no", "yes"),
    "closure": ("back_zip", "side_zip", "front_buttons", "front_ties", "none"),
    "skirt": ("none", "a_line", "half_circle", "full_circle", "gathered"),
    "pockets": ("no", "yes"),
}
DEFAULTS = {
    "fit": "fitted",
    "neck": "round",
    "collar": "none",
    "sleeve": "none",
    "cuff": "no",
    "closure": "back_zip",
    "skirt": "a_line",
    "pockets": "no",
}
_ORDER = ("fit", "neck", "collar", "sleeve", "cuff", "closure", "skirt", "pockets")
_KEY = re.compile(r"^build:(dress|top)(;[a-z_]+=[a-z_]+){0,8}$")


class BuildError(ValueError):
    pass


@dataclass(frozen=True)
class Design:
    kind: str
    fit: str = "fitted"
    neck: str = "round"
    collar: str = "none"
    sleeve: str = "none"
    cuff: str = "no"
    closure: str = "back_zip"
    skirt: str = "a_line"
    pockets: str = "no"

    @staticmethod
    def make(kind: str, **features: str) -> Design:
        """A normalised design: unknown values refused, conflicting choices settled."""
        if kind not in OPTIONS["kind"]:
            raise BuildError(f"kind must be one of {OPTIONS['kind']}")
        f = {**DEFAULTS, **{k: v for k, v in features.items() if v is not None}}
        for k, v in f.items():
            if k not in OPTIONS:
                raise BuildError(f"'{k}' is not a design feature")
            if v not in OPTIONS[k]:
                raise BuildError(f"{k} must be one of {OPTIONS[k]}")
        if kind == "top":
            f["skirt"] = "none"
            f["pockets"] = "no"
        elif f["skirt"] == "none":
            f["skirt"] = "a_line"
        if f["collar"] != "none":
            f["neck"] = "high"  # a collar sits on a high round neckline
        if f["sleeve"] not in ("puff", "full", "three_quarter", "elbow"):
            f["cuff"] = "no"
        if f["closure"] == "none" and f["collar"] != "none":
            f["closure"] = "back_zip"  # a collar needs an opening
        return Design(kind, **f)

    def key(self) -> str:
        return KEY_PREFIX + self.kind + "".join(f";{k}={getattr(self, k)}" for k in _ORDER)

    @staticmethod
    def parse(key: str) -> Design:
        if not _KEY.match(key):
            raise BuildError("not a design key")
        head, *rest = key[len(KEY_PREFIX) :].split(";")
        feats = dict(p.split("=", 1) for p in rest)
        return Design.make(head, **feats)

    # --------------------------------------------------------------- naming
    def name(self) -> str:
        words = {
            "sleeve": {
                "none": "sleeveless",
                "cap": "cap sleeves",
                "short": "short sleeves",
                "elbow": "elbow sleeves",
                "three_quarter": "three-quarter sleeves",
                "full": "full sleeves",
                "bell": "bell sleeves",
                "puff": "puff sleeves",
            }[self.sleeve],
            "collar": {"none": "", "shirt": "shirt collar", "stand": "stand collar"}[self.collar],
            "closure": {
                "back_zip": "",
                "side_zip": "",
                "front_buttons": "button front",
                "front_ties": "front ties",
                "none": "",
            }[self.closure],
            "skirt": {
                "none": "",
                "a_line": "A-line skirt",
                "half_circle": "half-circle skirt",
                "full_circle": "full-circle skirt",
                "gathered": "gathered skirt",
            }[self.skirt],
        }
        sleeveless = self.sleeve == "none"
        bits = [
            b for b in (words["collar"], "" if sleeveless else words["sleeve"], words["closure"], words["skirt"]) if b
        ]
        head = f"{'Fitted' if self.fit == 'fitted' else 'Relaxed'} {'dress' if self.kind == 'dress' else 'top'}"
        if sleeveless:
            head = "Sleeveless " + head.lower()
        return head + (" with " + ", ".join(bits) if bits else "")

    def blocks(self) -> list[str]:
        out = ["Bodice: choli / saree-blouse block (Zarapkar pp. 87-89)" + (", darted" if self.fit == "fitted" else "")]
        if self.collar == "shirt":
            out.append("Collar: shirt collar (fall and stand) drafted on the bodice's neckline")
        elif self.collar == "stand":
            out.append("Collar: stand collar (p. 67) drafted on the bodice's neckline")
        if self.sleeve == "puff":
            out.append("Sleeve: Puffed sleeve - 1 (p. 51)")
        elif self.sleeve != "none":
            out.append(
                "Sleeve: ladies' plain sleeve (p. 46)" + (", flared at the hem" if self.sleeve == "bell" else "")
            )
        if self.cuff == "yes":
            out.append("Cuff: sleeve band (p. 50)")
        if self.skirt == "a_line":
            out.append("Skirt: A-line panels (gore skirt, p. 35)")
        elif self.skirt in ("half_circle", "full_circle"):
            out.append("Skirt: circular panels (umbrella / flared skirt, pp. 40-42)")
        elif self.skirt == "gathered":
            out.append("Skirt: gathered panels (frock skirt, p. 75)")
        return out


def is_build(draft_id: str) -> bool:
    return draft_id.startswith(KEY_PREFIX)


# ------------------------------------------------------------------ the draft text


def _sleeve_defaults(sleeve: str) -> tuple[int, int]:
    """Example sleeve length and round (mm) for a sleeve style."""
    return {
        "cap": (80, 320),
        "short": (180, 300),
        "puff": (150, 300),
        "elbow": (300, 270),
        "three_quarter": (420, 240),
        "full": (580, 200),
        "bell": (420, 260),
    }.get(sleeve, (0, 0))


def draft_text(d: Design) -> str:  # noqa: C901 - one straight-line writer
    fitted = d.fit == "fitted"
    front_open = d.closure in ("front_buttons", "front_ties")
    back_seam = d.closure == "back_zip"
    has_sleeve = d.sleeve != "none"
    dress = d.kind == "dress"
    lines: list[str] = []
    a = lines.append

    a("# INTERNAL PROTOTYPE — NOT FOR PRODUCTION OR CUTTING.")
    a("# Not reviewed by a Pattern SME. Commercial-use rights PENDING (R-0015).")
    a(f"# Built design ({d.key()}).")
    a("# Generated by the design builder from drafting blocks; see the block list.")
    a("# Units: x to the right, y up; the centre front / back is on the right.")
    a("")
    a(f"draft built_{d.kind} version 1")
    a(f"garment {d.kind}")
    a("status internal_prototype")
    a('source "Built design: blocks from K. R. Zarapkar & A. K. Zarapkar, Zarapkar System of Cutting (Navneet/Gala)"')
    a('source "Generated as an internal engineering prototype; commercial-use rights pending owner decision (R-0015)"')
    a("")
    a("input chest")
    a("input waist")
    a("input waist_length")
    a("input shoulder")
    if has_sleeve and d.sleeve != "cap":
        a("input sleeve_length")
        a("input sleeve_round")
    if dress:
        a("input skirt_length")
    else:
        a("input full_length")
        a("input seat")
    a("")
    rng = {"round": "8cm..12cm", "high": "6.5cm..9cm", "v": "12cm..22cm", "square": "8cm..14cm"}[d.neck]
    a("# Depth of the front neck below the shoulder line.")
    a(f"param front_neck_depth range {rng}")
    if d.skirt == "a_line":
        a("# Extra hem width at each side seam of each skirt panel.")
        a("param skirt_flare range 6cm..18cm")
    if d.skirt == "gathered":
        a("# Extra width gathered into each quarter of the waist.")
        a("param gather_fullness range 10cm..40cm")
    if d.sleeve == "puff":
        a("# p. 51: 2 to 4 cm extra length for the puff.")
        a("param sleeve_fullness range 2cm..4cm")
    if d.sleeve == "bell":
        a("# Extra width at the sleeve hem for the bell.")
        a("param bell_flare range 4cm..12cm")
    if d.cuff == "yes":
        a("param cuff_width range 2.5cm..5cm")
    if d.collar == "shirt":
        a("param stand_height range 2.5cm..3.5cm")
        a("param fall_width range 4cm..5.5cm")
    if d.collar == "stand":
        a("param stand_height range 2.5cm..4.5cm")
    if d.closure == "front_ties":
        a("param tie_width range 1.5cm..3cm")
        a("param tie_length range 30cm..45cm")
    a("")
    a("# p. 24 note 6: 1 cm seam allowance is included in all the drafts.")
    a("let seam_allowance = 1cm")
    a(f"let cb_allowance = {'1.5cm' if back_seam else '0cm'}")
    a("let hem = 3cm")
    if fitted:
        a("let waist_ease = 1cm")
        a("let waist_dart = 2cm")
    else:
        a("let waist_ease = 4cm")
        a("let waist_dart = 0cm")
    a("let side_dart = 1.5cm")
    a("let dart_short = 2.5cm")
    a("let quarter_waist = waist / 4 + waist_ease")
    if front_open:
        a("# Cut-on front facing beyond the centre front (button stand 2 cm + facing).")
        a(f"let front_extension = {'6cm' if d.closure == 'front_buttons' else '4cm'}")
    a("")

    # ---------------- bodice length / hem levels
    if dress:
        back_low, front_low = "b2", "f2"
    else:
        back_low, front_low = "bh", "fh"

    # ---------------- back
    a("# ---------- Back bodice (choli / saree-blouse back, pp. 88-89) ----------")
    a("point b0 = origin")
    a("point b1 = b0 down chest / 8 + 5cm")
    a("point b2 = b0 down waist_length")
    back_neck = "2.5cm" if d.neck in ("v", "square") else "2cm"
    a(f"point b3 = b0 down {back_neck}")
    a("point b4 = b0 left chest / 12" + (" + 1cm" if d.neck in ("v", "square") else ""))
    a("point b5 = b0 left shoulder + 1cm")
    a("point b7 = b5 down 1.5cm")
    a("point b8 = b1 left chest / 4 + 1.5cm" + (" + 1.5cm" if not fitted else "") + " + cb_allowance")
    a("point b10 = b2 left quarter_waist + waist_dart + seam_allowance + cb_allowance")
    if not dress:
        a("point bh = b0 down full_length")
        a("point bhs = bh left seat / 4 + 2cm + seam_allowance + cb_allowance")
    if fitted:
        a("point b11 = b2 left chest / 12 + 1.5cm + cb_allowance")
        a("point b12 = b11 up dist(b1, b2) - 3cm")
        a("point b11a = b11 left waist_dart / 2")
        a("point b11b = b11 right waist_dart / 2")
        if not dress:
            a("point b13 = b11 down 12cm")
    a("")
    piece_back = "quantity 2 mirror pair" if back_seam else "quantity 1 mirror on_fold"
    a(f'piece back_bodice "Back {"bodice" if dress else ""} - built design (prototype)" {piece_back}')
    a("  curve b3 b4 start left end up")
    a("  line b4 b7")
    a("  curve b7 b8 start down end left")
    a("  line b8 b10")
    if dress:
        a("  line b10 b2")
        a("  line b2 b3")
        if back_seam:
            a("  allowance b3 b3 seam_allowance included")
        else:
            a("  allowance b3 b2 seam_allowance included")
            a("  allowance b2 b3 0mm included")
    else:
        a("  line b10 bhs")
        a("  line bhs bh")
        a("  line bh b3")
        a("  allowance b3 bhs seam_allowance included")
        a("  allowance bhs bh hem added")
        a("  allowance bh b3 " + ("seam_allowance included" if back_seam else "0mm included"))
    if fitted:
        a("  dart waist_dart b11 b12 width waist_dart")
        a("  internal waist_dart_a b11a b12")
        a("  internal waist_dart_b b11b b12")
        if not dress:
            a("  internal waist_dart_c b11a b13")
            a("  internal waist_dart_d b11b b13")
    if back_seam:
        a("  mark zip_top b2 forward 15cm" if dress else "  mark zip_bottom b3 back 35cm")
    a("  notch side_waist b10")
    a(f"  grain {back_low} b3 fixed")
    a("end")
    a("")

    # ---------------- front
    a("# ---------- Front bodice (choli front, pp. 87-88) ----------")
    a("point f0 = origin")
    a("point f1 = f0 down chest / 8 + 5cm")
    a("point f2 = f0 down waist_length + 1.5cm")
    a("point f3 = f0 down front_neck_depth")
    a("point f4 = f0 left chest / 12 + 1cm" + (" + 1cm" if d.neck in ("v", "square") else ""))
    a("point f5 = f0 left shoulder + 1cm")
    a("point f6 = xy f5 f1")
    a("point f7 = f5 down 1.5cm")
    a("point f8 = f1 left chest / 4 + 2.5cm" + (" + 1.5cm" if not fitted else ""))
    a("point f9 = bisector f5 f6 f1 2.5cm")
    a("point f10 = f2 left quarter_waist + waist_dart + seam_allowance")
    if not dress:
        a("point fh = f0 down full_length + 1.5cm")
        a("point fhs = fh left seat / 4 + 2cm + seam_allowance")
    a("point f11 = f2 left chest / 12 + 2cm")
    a("point f12 = along f8 f10 chest / 12")
    a("point fb = xy f11 f12")
    a("point f12t = fb left dart_short")
    a("point f12a = along f12 f8 side_dart / 2")
    a("point f12b = along f12 f10 side_dart / 2")
    if fitted:
        a("point f11t = fb down dart_short")
        a("point f11a = f11 left waist_dart / 2")
        a("point f11b = f11 right waist_dart / 2")
        if not dress:
            a("point f13 = f11 down 12cm")
    if d.neck == "square":
        a("point fq = xy f4 f3")
    if front_open:
        a("point fa = f3 right front_extension")
        a(f"point fz = {front_low} right front_extension")
    a("")
    piece_front = "quantity 2 mirror pair" if front_open else "quantity 1 mirror on_fold"
    a(f'piece front_bodice "Front {"bodice" if dress else ""} - built design (prototype)" {piece_front}')
    if d.neck in ("round", "high"):
        a("  curve f3 f4 start left end up")
    elif d.neck == "v":
        a("  line f3 f4")
    else:
        a("  line f3 fq")
        a("  line fq f4")
    a("  line f4 f7")
    a("  curve f7 f9 f8 end left")
    a("  line f8 f10")
    if dress:
        a(f"  line f10 {front_low}")
    else:
        a("  line f10 fhs")
        a("  line fhs fh")
    if front_open:
        a(f"  line {front_low} fz")
        a("  line fz fa")
        a("  line fa f3")
        if dress:
            a("  allowance f3 f3 seam_allowance included")
        else:
            a("  allowance f3 fhs seam_allowance included")
            a("  allowance fhs fz hem added")
            a("  allowance fz f3 seam_allowance included")
    else:
        a(f"  line {front_low} f3")
        if dress:
            a("  allowance f3 f2 seam_allowance included")
        else:
            a("  allowance f3 fhs seam_allowance included")
            a("  allowance fhs fh hem added")
        a(f"  allowance {front_low} f3 0mm included")
    a("  dart bust_dart f12 f12t width side_dart")
    a("  internal bust_dart_a f12a f12t")
    a("  internal bust_dart_b f12b f12t")
    if fitted:
        a("  dart waist_dart f11 f11t width waist_dart")
        a("  internal waist_dart_a f11a f11t")
        a("  internal waist_dart_b f11b f11t")
        if not dress:
            a("  internal waist_dart_c f11a f13")
            a("  internal waist_dart_d f11b f13")
    if front_open:
        a(f"  internal centre_front f3 {front_low}")
    a("  notch side_waist f10")
    a(f"  grain {front_low} f3 fixed")
    a("end")
    if front_open:
        n = 2 if d.closure == "front_ties" else (5 if dress else 6)
        for i in range(1, n + 1):
            a(f"point fk{i} = along f3 {front_low} dist(f3, {front_low}) * {i} / {n + 1}")
            a(f"point fk{i}e = fk{i} right 1.5cm")
        # Marks go in a second front block: internals must follow the piece's points.
        lines[:] = _insert_internals(
            lines,
            "front_bodice",
            [
                f"  internal {'tie' if d.closure == 'front_ties' else 'button'}_{i} fk{i} fk{i}e"
                for i in range(1, n + 1)
            ],
        )
    a("")

    # ---------------- sleeve
    if d.sleeve == "puff":
        a("# ---------- Puffed sleeve - 1 (p. 51), fold 2-0 shown open ----------")
        a("point s0 = origin")
        a("point s1 = s0 down chest / 8 + 6.5cm + 3.75cm")
        a("point s2 = s0 left sleeve_length + 1cm + sleeve_fullness")
        a("point s3 = xy s2 s1")
        a("point s4 = s1 left chest / 8")
        a("point sx = s0 down 3.75cm")
        a("point s5 = sx down 2.5cm")
        a("point s6 = midpoint s4 s5")
        a("point s7 = normal s5 s4 s6 2cm")
        a("point s10 = s3 up 4cm")
        a("point s11 = s10 right 2cm")
        a("point m1 = s0 up dist(s0, s1)")
        a("point m4 = m1 left dist(s1, s4)")
        a("point m5 = s0 up dist(s0, s5)")
        a("point m8 = m4 down 5cm")
        a("point m9 = midpoint m8 m5")
        a("point g10 = xy s10 s0")
        a("point m10 = g10 up dist(s10, g10)")
        a("point g11 = xy s11 s0")
        a("point m11 = g11 up dist(s11, g11)")
        a("")
        a('piece sleeve "Sleeve - puffed sleeve (prototype)" quantity 2 mirror pair')
        a("  line s11 s4")
        a("  curve s4 s7 s5")
        a("  line s5 s0")
        a("  line s0 m5")
        a("  curve m5 m9 m8 m4 start up end up")
        a("  line m4 m11")
        a("  curve m11 m10")
        a("  line m10 s10")
        a("  curve s10 s11")
        if d.cuff == "yes":
            a("  allowance s11 s11 seam_allowance included")
        else:
            a("  allowance s11 m10 seam_allowance included")
            a("  allowance m10 s10 2cm added")
            a("  allowance s10 s11 seam_allowance included")
        a("  notch crown s0")
        a("  notch gather_front s5")
        a("  notch gather_back m5")
        a("  grain s2 s0 fixed")
        a("end")
        a("")
    elif d.sleeve == "cap":
        a("# ---------- Cap sleeve (p. 48): plain sleeve crown, 2-0 = 1/8 chest + 5 to 6.5 ----------")
        a("point s0 = origin")
        a("point s1 = s0 down chest / 8 + 6.5cm")
        a("point s2 = s0 left chest / 8 + 5.75cm")
        a("point s4 = s1 left chest / 8")
        a("point s5 = s0 down 2.5cm")
        a("point s6 = midpoint s4 s5")
        a("point s7 = normal s5 s4 s6 2cm")
        a("point m1 = s0 up dist(s0, s1)")
        a("point m4 = m1 left dist(s1, s4)")
        a("point m5 = s0 up 2.5cm")
        a("point m8 = m4 down 5cm")
        a("point m9 = midpoint m8 m5")
        a("")
        a('piece sleeve "Sleeve - cap sleeve (prototype)" quantity 2 mirror pair')
        a("  curve s4 s7 s5")
        a("  line s5 s0")
        a("  curve s0 m9 m8 m4 start up end up")
        a("  curve m4 s2 s4 end right")
        a("  allowance s4 s4 seam_allowance included")
        a("  notch crown s0")
        a("  grain s2 s0 fixed")
        a("end")
        a("")
    elif has_sleeve:
        a("# ---------- Ladies' plain sleeve (p. 46), fold 2-0 shown open ----------")
        a("point s0 = origin")
        a("point s1 = s0 down chest / 8 + 6.5cm")
        a("point s2 = s0 left sleeve_length + 1cm")
        a("point s4 = s1 left chest / 8")
        a("point s5 = s0 down 2.5cm")
        a("point s6 = midpoint s4 s5")
        a("point s7 = normal s5 s4 s6 2cm")
        extra = " + bell_flare" if d.sleeve == "bell" else ""
        a(f"point s10 = s2 down sleeve_round / 2 + 1.5cm{extra}")
        a("point m1 = s0 up dist(s0, s1)")
        a("point m4 = m1 left dist(s1, s4)")
        a("point m5 = s0 up 2.5cm")
        a("point m8 = m4 down 5cm")
        a("point m9 = midpoint m8 m5")
        a("point m10 = s2 up dist(s2, s10)")
        a("")
        a('piece sleeve "Sleeve - plain sleeve (prototype)" quantity 2 mirror pair')
        a("  line s10 s4")
        a("  curve s4 s7 s5")
        a("  line s5 s0")
        a("  curve s0 m9 m8 m4 start up end up")
        a("  line m4 m10")
        a("  line m10 s10")
        if d.cuff == "yes":
            a("  allowance s10 s10 seam_allowance included")
        else:
            a("  allowance s10 m10 seam_allowance included")
            a("  allowance m10 s10 3cm added")
        a("  notch crown s0")
        a("  grain s2 s0 fixed")
        a("end")
        a("")
    if d.cuff == "yes":
        a("# ---------- Cuff (sleeve band p. 50), folded lengthwise ----------")
        a("point u0 = origin")
        a("point u1 = u0 left sleeve_round + 3cm")
        a("point u2 = u1 down cuff_width * 2 + seam_allowance * 2")
        a("point u3 = xy u0 u2")
        a("point uf = u0 down cuff_width + seam_allowance")
        a("point uf1 = xy u1 uf")
        a("")
        a('piece sleeve_cuff "Sleeve cuff - folded band (prototype)" quantity 2 mirror none')
        a("  line u0 u1")
        a("  line u1 u2")
        a("  line u2 u3")
        a("  line u3 u0")
        a("  allowance u0 u0 seam_allowance included")
        a("  internal fold_line uf uf1")
        a("  grain u1 u0 fixed")
        a("end")
        a("")

    # ---------------- collar
    if d.collar != "none":
        a("# Half the neckline (back + front neck curves), from the chords.")
        a("let half_neck = dist(b3, b4) * 1.14 + dist(f3, f4) * 1.12 + seam_allowance")
        a("point k0 = origin")
        a("point k1 = k0 up stand_height")
        a("point k2 = k0 right half_neck")
        a("point k3 = k2 up 1.25cm")
        a("point k4 = k3 up stand_height - 0.5cm")
        a("")
        label = "Collar stand - shirt collar" if d.collar == "shirt" else "Stand collar"
        a(f'piece collar_stand "{label}, centre back on the fold (prototype)" quantity 2 mirror on_fold')
        a("  curve k0 k3 start right")
        a("  line k3 k4")
        a("  curve k4 k1 end left")
        a("  line k1 k0")
        a("  allowance k0 k1 seam_allowance included")
        a("  allowance k1 k0 0mm included")
        a("  grain k0 k1 fixed")
        a("end")
        a("")
    if d.collar == "shirt":
        a("point c0 = origin")
        a("point c1 = c0 up fall_width")
        a("point c2 = c0 right half_neck")
        a("point c2u = c2 up 0.75cm")
        a("point c3a = c2u right 2cm")
        a("point c3 = c3a up fall_width + 1cm")
        a("")
        a('piece collar "Collar fall - shirt collar, centre back on the fold (prototype)" quantity 2 mirror on_fold')
        a("  curve c0 c2u start right")
        a("  line c2u c3")
        a("  curve c3 c1 end left")
        a("  line c1 c0")
        a("  allowance c0 c1 seam_allowance included")
        a("  allowance c1 c0 0mm included")
        a("  grain c0 c1 fixed")
        a("end")
        a("")

    # ---------------- skirt
    if dress:
        a("# The skirt's waist sewing line equals the bodice's: quarter waist each panel.")
        _skirt(a, d, "front_skirt", "q", "Front skirt", back=False)
        _skirt(a, d, "back_skirt", "r", "Back skirt", back=back_seam)
        a("point w0 = origin")
        a("point w1 = w0 left quarter_waist + seam_allowance + cb_allowance")
        a("point w2 = w1 down 5cm")
        a("point w3 = xy w0 w2")
        a("")
        a('piece waist_facing "Waist seam facing (prototype)" quantity 4 mirror pair')
        a("  line w0 w1")
        a("  line w1 w2")
        a("  line w2 w3")
        a("  line w3 w0")
        a("  allowance w0 w0 seam_allowance included")
        a("  grain w1 w0 fixed")
        a("end")
        a("")
    if d.pockets == "yes":
        a("point o0 = origin")
        a("point o1 = o0 down 18cm")
        a("point o2 = o0 right 14cm")
        a("point o3 = o2 down 17cm")
        a("point o4 = o1 right 8cm")
        a("point o4d = o4 down 4cm")
        a("")
        a('piece pocket_bag "Pocket bag - side-seam pocket (prototype)" quantity 4 mirror pair')
        a("  line o0 o2")
        a("  line o2 o3")
        a("  curve o3 o4d o1")
        a("  line o1 o0")
        a("  allowance o0 o0 seam_allowance included")
        a("  grain o1 o0 fixed")
        a("end")
        a("")
    if d.closure == "front_ties":
        a("point t0 = origin")
        a("point t1 = t0 left tie_length + seam_allowance")
        a("point t2 = t1 down tie_width * 2 + seam_allowance * 2")
        a("point t3 = xy t0 t2")
        a("point tf = t0 down tie_width + seam_allowance")
        a("point tf1 = xy t1 tf")
        a("")
        a('piece tie_strap "Tie strap - fold lengthwise (prototype)" quantity 4 mirror none')
        a("  line t0 t1")
        a("  line t1 t2")
        a("  line t2 t3")
        a("  line t3 t0")
        a("  allowance t0 t0 seam_allowance included")
        a("  internal fold_line tf tf1")
        a("  grain t1 t0 fixed")
        a("end")
        a("")

    # ---------------- checks
    a("measure front_neck front_bodice f3 f4")
    a("measure back_neck back_bodice b3 b4")
    a("measure front_armhole front_bodice f7 f8")
    a("measure back_armhole back_bodice b7 b8")
    a("measure front_side_seam front_bodice f8 f10")
    a("measure back_side_seam back_bodice b8 b10")
    if has_sleeve:
        a("measure sleeve_head sleeve s4 m4")
    if d.collar != "none":
        a("measure collar_neck collar_stand k0 k3")
    if dress:
        a("measure front_bodice_waist front_bodice f10 f2")
        a("measure back_bodice_waist back_bodice b10 b2")
        a("measure front_skirt_waist front_skirt q0 q2")
        a("measure back_skirt_waist back_skirt r0 r2")
    return "\n".join(lines) + "\n"


def _insert_internals(lines: list[str], piece: str, internals: list[str]) -> list[str]:
    """Put internal lines into a piece block (before its 'end'); the points must precede the piece."""
    start = next(i for i, ln in enumerate(lines) if ln.startswith(f"piece {piece} "))
    end = next(i for i in range(start, len(lines)) if lines[i] == "end")
    # Move the point statements written after the piece to just before it.
    tail = lines[end + 1 :]
    pts = [ln for ln in tail if ln.startswith("point fk")]
    rest = [ln for ln in tail if not ln.startswith("point fk")]
    return lines[:start] + pts + lines[start:end] + internals + [lines[end]] + rest


def _skirt(a, d: Design, piece: str, p: str, title: str, back: bool) -> None:  # type: ignore[no-untyped-def]
    cb = " + cb_allowance" if back else ""
    qty = "quantity 2 mirror pair" if back else "quantity 1 mirror on_fold"
    cf_allow = "seam_allowance included" if back else "0mm included"
    a(f"# ---------- {title} ----------")
    a(f"point {p}0 = origin")
    a(f"point {p}1 = {p}0 down skirt_length")
    if d.skirt == "a_line":
        a(f"point {p}w = {p}0 left quarter_waist + seam_allowance{cb}")
        a(f"point {p}2 = {p}w up 0.75cm")
        a(f"point {p}3 = {p}1 left dist({p}0, {p}w) + skirt_flare")
        a(f"point {p}4 = along {p}2 {p}3 dist({p}0, {p}1)")
        a("")
        a(f'piece {piece} "{title} panel - A-line (prototype)" {qty}')
        a(f"  curve {p}0 {p}2 start left")
        a(f"  line {p}2 {p}4")
        a(f"  curve {p}4 {p}1 end right")
        a(f"  line {p}1 {p}0")
        a(f"  allowance {p}0 {p}4 seam_allowance included")
        a(f"  allowance {p}4 {p}1 hem added")
        a(f"  allowance {p}1 {p}0 {cf_allow}")
        side, side_hem = f"{p}2", f"{p}4"
    elif d.skirt == "gathered":
        a(f"point {p}2 = {p}0 left quarter_waist + seam_allowance{cb} + gather_fullness")
        a(f"point {p}4 = xy {p}2 {p}1")
        a("")
        a(f'piece {piece} "{title} panel - gathered (prototype)" {qty}')
        a(f"  line {p}0 {p}2")
        a(f"  line {p}2 {p}4")
        a(f"  line {p}4 {p}1")
        a(f"  line {p}1 {p}0")
        a(f"  allowance {p}0 {p}4 seam_allowance included")
        a(f"  allowance {p}4 {p}1 hem added")
        a(f"  allowance {p}1 {p}0 {cf_allow}")
        a(f"  mark gather_end {p}0 forward quarter_waist")
        side, side_hem = f"{p}2", f"{p}4"
    else:
        # Circular panel on a centre line: angle 45 deg (half circle) or 90 deg (full).
        frac = "2" if d.skirt == "half_circle" else "1"
        # Waist arc = quarter waist (+ allowances); radius r = arc / angle.
        angle = "0.78539816" if d.skirt == "half_circle" else "1.57079633"
        a(f"let {p}_r = (quarter_waist + seam_allowance{cb}) / {angle} - seam_allowance")
        a(f"point {p}c = {p}0 up {p}_r")
        a(f"point {p}h = {p}c down {p}_r + skirt_length")
        a(f"point {p}q = {p}c left {p}_r")
        if frac == "2":
            a(f"point {p}2 = bisector {p}0 {p}c {p}q {p}_r")
        else:
            a(f"point {p}2 = {p}c left {p}_r")
        a(f"point {p}4 = extend {p}c {p}2 skirt_length")
        a(f"point {p}i = bisector {p}0 {p}c {p}2 {p}_r")
        a(f"point {p}o = bisector {p}0 {p}c {p}2 {p}_r + skirt_length")
        a("")
        a(f'piece {piece} "{title} panel - circular (prototype)" {qty}')
        a(f"  curve {p}0 {p}i {p}2")
        a(f"  line {p}2 {p}4")
        a(f"  curve {p}4 {p}o {p}h")
        a(f"  line {p}h {p}0")
        a(f"  allowance {p}0 {p}4 seam_allowance included")
        a(f"  allowance {p}4 {p}h 2cm added")
        a(f"  allowance {p}h {p}0 {cf_allow}")
        side, side_hem = f"{p}2", f"{p}4"
        a(f"  grain {p}h {p}0 fixed")
    if d.pockets == "yes":
        a(f"  mark pocket_top {side} forward 3cm")
        a(f"  mark pocket_bottom {side} forward 19cm")
    if back and d.closure == "back_zip":
        a(f"  mark zip_bottom {p}0 back 20cm")
    a(f"  notch side_waist {side}")
    if d.skirt not in ("half_circle", "full_circle"):
        a(f"  grain {p}1 {p}0 fixed")
    a("end")
    a("")
    _ = side_hem


# ------------------------------------------------------------------ the catalogue entry


def build(d: Design) -> GarmentDraft:
    """The design as a garment draft (with its draft text) for intake and drafting."""
    from .garment_intake import Field, GarmentDraft, PointLabel  # local: avoid an import cycle

    has_sleeve = d.sleeve != "none"
    m = [
        Field("chest", "Chest", "Round the fullest part of the chest (bust), under the arms."),
        Field("waist", "Waist", "Round the natural waist."),
        Field("waist_length", "Waist length", "From the highest shoulder point at the neck down to the natural waist."),
        Field(
            "shoulder", "Shoulder", "Half the shoulder width: from the centre of the back neck to the shoulder point."
        ),
    ]
    if has_sleeve and d.sleeve != "cap":
        m.append(
            Field("sleeve_length", "Sleeve length", "From the shoulder point down the arm to where the sleeve ends.")
        )
        m.append(Field("sleeve_round", "Sleeve round", "Round the arm where the sleeve (or cuff) ends."))
    if d.kind == "dress":
        m.append(Field("skirt_length", "Skirt length", "From the natural waist down to the hem."))
    else:
        m.append(Field("full_length", "Full length", "From the highest shoulder point at the neck down to the hem."))
        m.append(Field("seat", "Seat / hip", "Round the fullest part of the hips."))
    rng = {"round": (80, 120), "high": (65, 90), "v": (120, 220), "square": (80, 140)}[d.neck]
    p = [Field("front_neck_depth", "Front neck depth", "Depth of the front neck below the shoulder line.", rng)]
    if d.skirt == "a_line":
        p.append(Field("skirt_flare", "Skirt flare", "Extra hem width at each side seam of each panel.", (60, 180)))
    if d.skirt == "gathered":
        p.append(
            Field("gather_fullness", "Gathers", "Extra width gathered into each quarter of the waist.", (100, 400))
        )
    if d.sleeve == "puff":
        p.append(Field("sleeve_fullness", "Sleeve fullness", "Extra sleeve length for the puff.", (20, 40)))
    if d.sleeve == "bell":
        p.append(Field("bell_flare", "Bell flare", "Extra width at the sleeve hem.", (40, 120)))
    if d.cuff == "yes":
        p.append(Field("cuff_width", "Cuff width", "Finished width of the cuff.", (25, 50)))
    if d.collar == "shirt":
        p.append(
            Field("stand_height", "Collar stand height", "Height of the collar stand at the centre back.", (25, 35))
        )
        p.append(Field("fall_width", "Collar width", "Width of the collar fall at the centre back.", (40, 55)))
    if d.collar == "stand":
        p.append(
            Field("stand_height", "Stand collar height", "Height of the stand collar at the centre back.", (25, 45))
        )
    if d.closure == "front_ties":
        p.append(Field("tie_width", "Tie width", "Finished width of each tie.", (15, 30)))
        p.append(Field("tie_length", "Tie length", "Finished length of each tie.", (300, 450)))

    sl, sr = _sleeve_defaults(d.sleeve)
    ex_m = {"chest": 860.0, "waist": 700.0, "waist_length": 380.0, "shoulder": 160.0}
    if has_sleeve and d.sleeve != "cap":
        ex_m.update(sleeve_length=float(sl), sleeve_round=float(sr))
    if d.kind == "dress":
        ex_m["skirt_length"] = 600.0
    else:
        ex_m.update(full_length=650.0, seat=940.0)
    ex_p = {f.code: (f.range_mm[0] + f.range_mm[1]) / 2 for f in p if f.range_mm}
    pieces = ["back_bodice", "front_bodice"]
    if has_sleeve:
        pieces.append("sleeve")
    if d.cuff == "yes":
        pieces.append("sleeve_cuff")
    if d.collar != "none":
        pieces.append("collar_stand")
    if d.collar == "shirt":
        pieces.append("collar")
    if d.kind == "dress":
        pieces += ["front_skirt", "back_skirt", "waist_facing"]
    if d.pockets == "yes":
        pieces.append("pocket_bag")
    if d.closure == "front_ties":
        pieces.append("tie_strap")
    labels = [
        PointLabel("f3", "Centre front neck", "right"),
        PointLabel("f7", "Front shoulder point", "up"),
        PointLabel("f8", "Front underarm", "left"),
        PointLabel("f10", "Front side waist", "left"),
        PointLabel("b7", "Back shoulder point", "up"),
        PointLabel("b8", "Back underarm", "left"),
        PointLabel("b10", "Back side waist", "left"),
    ]
    if has_sleeve:
        labels.append(PointLabel("s0", "Sleeve crown", "right"))
    checks = ["New design built from blocks: a pattern maker must check the fit and every join."]
    if has_sleeve:
        checks.append(
            "Check the sleeve head against the armhole"
            + (" (a puffed sleeve is gathered between the notches)." if d.sleeve == "puff" else ": 2.5 to 4 cm ease.")
        )
    if d.collar != "none":
        checks.append("Check the collar's neck edge against the neckline (front + back).")
    if d.kind == "dress":
        checks.append("The skirt waist equals the bodice waist (darts closed); check the side seams meet.")
    return GarmentDraft(
        draft_id=d.key(),
        draft_version=1,
        garment_family=d.kind,
        display_name=d.name(),
        description="New design built from drafting blocks: " + d.name() + ".",
        status="internal_prototype",
        rights_status="pending",
        source="Built design on Zarapkar System of Cutting blocks",
        style_keywords=(),
        measurements=tuple(m),
        parameters=tuple(p),
        pieces=tuple(pieces),
        draft_path=pathlib.Path("built.draft"),
        points=tuple(labels),
        length_measurement="skirt_length" if d.kind == "dress" else "full_length",
        example={"measurements_mm": ex_m, "params_mm": ex_p},
        draft_text=draft_text(d),
        mixed_from=tuple(d.blocks()),
        checks=tuple(checks),
        field_map=(),
    )


# ------------------------------------------------------------------ reading a description

_WORDS: dict[str, list[tuple[str, str]]] = {
    "kind": [
        (r"\b(dress|gown|frock|maxi|midi)\b", "dress"),
        (r"\b(top|blouse|tunic|crop top|peplum|shirt|kurti)\b", "top"),
    ],
    "fit": [
        (r"\b(relaxed|loose|boxy|easy fit|oversized)\b", "relaxed"),
        (r"\b(fitted|darts?|choli|bodice)\b", "fitted"),
    ],
    "neck": [
        (r"\bv[- ]?neck(line)?\b", "v"),
        (r"\bsquare neck(line)?\b", "square"),
        (r"\b(high neck|round neck(line)?|crew neck)\b", "round"),
    ],
    "collar": [
        (r"\b(shirt[- ]style collar|shirt collar|collar stand|spread collar|pointed collar)\b", "shirt"),
        (r"\b(stand collar|mandarin collar|band collar|chinese collar|nehru collar)\b", "stand"),
    ],
    "sleeve": [
        (r"\b(sleeveless|no sleeves?|without sleeves?)\b", "none"),
        (r"\b(puff(ed)? sleeves?|puff)\b", "puff"),
        (r"\bbell sleeves?\b", "bell"),
        (r"\bcap sleeves?\b", "cap"),
        (r"\b(three[- ]quarter|3/4)(th)? sleeves?\b", "three_quarter"),
        (r"\belbow[- ]length sleeves?|elbow sleeves?\b", "elbow"),
        (r"\b(full|long) sleeves?\b", "full"),
        (r"\b(short|half) sleeves?\b", "short"),
    ],
    "cuff": [(r"\bcuffs?\b", "yes")],
    "closure": [
        (r"\b(front[- ]ties?|tie[- ]front|ties at the (centre|center) front|fabric ties|tie closure)\b", "front_ties"),
        (r"\b(button(ed)?[- ](front|down|up)|front buttons|buttons? at the front)\b", "front_buttons"),
        (r"\bside zip(per)?\b", "side_zip"),
        (r"\b(back zip(per)?|(centre|center)[- ]back zip(per)?|concealed zip(per)?|invisible zip(per)?)\b", "back_zip"),
    ],
    "skirt": [
        (r"\b(full[- ]circle|circular|umbrella)\b", "full_circle"),
        (r"\b(half[- ]circle|flared|flare|skater)\b", "half_circle"),
        (r"\b(a[- ]line)\b", "a_line"),
        (r"\b(gathered|tiered|ruffled|dirndl)\b", "gathered"),
    ],
    "pockets": [(r"\bpockets?\b", "yes")],
}


def read_design(text: str) -> Design | None:
    """The design a free description asks for, or None when it names no body (dress / top)."""
    low = text.lower()
    found: dict[str, str] = {}
    for feat, pats in _WORDS.items():
        for pat, val in pats:
            if re.search(pat, low):
                found[feat] = val
                break
    kind = found.pop("kind", None)
    if kind is None:
        return None
    # "moderately flared A-line": A-line wins over the generic "flared".
    if found.get("skirt") == "half_circle" and re.search(r"\ba[- ]line\b", low):
        found["skirt"] = "a_line"
    return Design.make(kind, **found)


def feature_count(text: str) -> int:
    low = text.lower()
    return sum(any(re.search(p, low) for p, _ in pats) for f, pats in _WORDS.items() if f != "kind")
