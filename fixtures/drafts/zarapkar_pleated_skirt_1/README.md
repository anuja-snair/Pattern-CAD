# Pleated skirt 1 — internal prototype draft (SPIKE-014)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0019). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`pleated_skirt_1.draft` encodes the *drafting method* of "Pleated Skirt - 1" (pp. 37–38) and "Waistbelt on single piece" (p. 34) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (waist 60, length 40, bottom 150, belt width 4 cm), a 4.5 cm hem turning (p. 38 says 4–5 cm) and a 4.5 cm belt overlap (p. 34 says 4–5 cm).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0019)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Two folds of cloth, fold at 0-2 | one skirt piece cut on the fold, quantity 2 (front and back) | — |
| 2 | 1-0 = about 3.25 cm | centre waist 3.25 cm below the line squared from 0 | 'About' — fixed at 3.25 cm; vary it? |
| 3 | 2-1 = length less belt width plus 1 cm | (length − belt width) + 1 cm | Same reading as the four gore skirt? |
| 4 | 3-0 = ¼ bottom + 1.5 cm; 4-2 same | 3 and 4 squared out from 0 and 2 | — |
| 5 | 5-3 = 3.25 cm | 5 is 3.25 cm in from 3 along the top line (the diagram), so the side seam 5→4 slopes | Is 5 inwards from 3 (not down)? It makes the waist line 1-5 match the book's 19 cm cloth for 1½ pleats. |
| 6 | Join and shape 1-5 | waist curve 1→5 leaving 1 square to the fold | — |
| 7 | 7-5 = 2 to 1; shape 6-7 | 7 along 5→4 at the centre length; hem curve 7→6 arriving level, straight 6→2 | — |
| 8 | Width of pleat (p. 37) | pleat = (chord 1-5 − (¼ waist + 1.5 cm)) ÷ 1.5, so the pleated waist always equals ¼ waist + 1.5 cm; the example gives 12.7 cm against the book's rounded 12.5 cm | Accept the computed pleat instead of a fixed 12.5 cm? |
| 9 | 8-1 = half a pleat, 9-8 = ⅛ waist, 10-9 = one pleat | marks along the waist sewing line from 1; notches at 8, 9, 10 as marks | Box or inverted: which way are the pleats folded? |
| 10 | 11-5 = ⅙ waist, side opening | mark on the side seam from 5 | — |
| 11 | Seams and turning | 1 cm included on the waist and side (p. 24 note 6); 4–5 cm hem turning added; none on the fold | — |
| 12 | Waistbelt (p. 34) | width = belt width; length = waist + overlap; 1 cm added all round; cut 1 | Belt cut double and folded? |
