# Baby skirt — internal prototype draft (SPIKE-014)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0019). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`baby_skirt.draft` encodes the *drafting method* of "Baby Skirt" (p. 39) and "Waistbelt on single piece" (p. 34) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (waist 50, full length 30, bottom 150, belt width 3.25 cm) and a 4.5 cm belt overlap (p. 34 says 4–5 cm).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0019)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Two folds, fold at 0-1 | one rectangle cut on the fold, quantity 2 (front and back) | — |
| 2 | 1-0 = full length less belt width plus 1 cm | (full length − belt width) + 1 cm | — |
| 3 | 2-0 = ¼ bottom + 1 cm; 3-1 same | rectangle 0-2-3-1 | — |
| 4 | Knife pleats (p. 28), cloth three times the waist | not laid out: the book gives no pleat positions; the maker pleats ¼ bottom + 1 cm down to the belt | Which pleat width and spacing? Should the pleats be marked? |
| 5 | 4-2 = ⅙ waist, side opening | mark on the side seam from 2 | — |
| 6 | 4 cm inturns at 3-1 | 4 cm hem turning added; 1 cm seam included on the waist and side | — |
| 7 | Buttons or suspenders (p. 32) | not encoded | Add straps as a piece? |
| 8 | Waistbelt (p. 34) | width = belt width; length = waist + overlap; 1 cm added all round; cut 1 | — |
