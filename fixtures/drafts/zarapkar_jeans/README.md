# Jeans — internal prototype draft (SPIKE-020)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0025). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`jeans.draft` encodes the *drafting method* of "Jeans" (pp. 132–133), drafted on the "Elephant Pants" (pp. 131–132) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Pleated Pants measures of p. 125 (full length 104, inside leg 73, waist 76, seat 92, belt width 4 cm) with a 40 cm bottom and an 8 cm yoke.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0025)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Front: any pants draft for the desired bottom | the Elephant Pants front with a narrow bottom (the leg tapers from ⅙ seat below the fork) | Is this the intended narrow-bottom front? |
| 2 | Back: no darts; 27-26 = ¼ waist + 2.5 | as written | — |
| 3 | 2-27 = 4; 1-26 = 7.5–9; cut on 1-2; add about 1 cm at 3 and shape 1-3-2 | yoke cut off along 1-3-2; 3 is 1 cm above the middle of 1-2 (the lower back gains it) | Which piece gains the 1 cm at 3? |
| 4 | 1.5–2 cm outside 1-3-2 on both sides | 1.5 cm added on the yoke seam of both pieces | — |
| 5 | Patch pocket (actual size): 10-6 = 14; 11-6 = 2; 12-10 = 2.5; 13-11 = 12.5; 14-12 = 14; 15 midway 11-13, 2 below | drafted as written; 3 cm added at the top, 1.5 cm round; not placed on the back | Where is the pocket placed? |
| 6 | Front pockets (fig. 3) | not encoded | — |
