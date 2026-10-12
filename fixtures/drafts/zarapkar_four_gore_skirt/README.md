# Four gore skirt — internal prototype draft (SPIKE-003)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0011). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`four_gore_skirt.draft` encodes the *drafting method* of "Four Gore Skirt" (p. 35)
and "Waistbelt on single piece" (p. 34) from K. R. Zarapkar & A. K. Zarapkar,
*Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the book; `b*`
are the waistbelt points. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (waist 60, full length 50, belt
width 4 cm) plus seat 92 cm, which this draft needs for the side-opening mark but
p. 35 does not list (taken from the Plain Skirt example, p. 36), and a 4.5 cm belt
overlap (p. 34 says 4–5 cm; chosen only so the example runs).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0011)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1–0 = 3.25 cm | the waist at the centre edge is 3.25 cm below the side; the waist line 3→1 is straight | Should the waist be shaped (curved) between 3 and 1? |
| 2 | 2–1 = full length less belt width plus 1 cm | (full length − belt width) + 1 cm, as in the trouser draft | Same reading as trouser item 1? |
| 3 | 5–3 = same as 2 to 1 | measured along the side line 3→4 | — |
| 4 | "Shape bottom 6-5" | curve 5→6 arriving level with the straight 6→2 | Accept the hem curve? |
| 5 | Dart at 8: 2.5 cm wide, 7.5 cm long | centred on 8 on the waist line, squared from the waist line; notches at both legs | Dart direction: square to the waist or parallel to the centre? |
| 6 | Seam allowance (p. 24 note 6) and inturns (p. 35: 4 cm) | 1 cm included on side, centre and waist edges; 4 cm hem inturn added below 2-6-5 | — |
| 7 | 7–3 = ⅙ seat, side opening | mark on the side seam at ⅙ seat from the waist, along the sewing line | — |
| 8 | Grain | parallel to the centre edge 2→1 | Grain on the centre edge or the middle of the gore? |
| 9 | Waistbelt (p. 34) | width = belt width; length = waist + overlap; 1 cm added all round for the cloth (canvas cut net); cut 1 | Is the belt cut double width and folded? |
| 10 | "Cut four pieces" | one gore piece, quantity 4 as mirrored pairs (2 front, 2 back); the cutting layout (fig. 3) is not encoded | — |
