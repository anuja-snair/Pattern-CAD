# Shorts with broad bottoms — internal prototype draft (SPIKE-019)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0024). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`broad_shorts.draft` encodes the *drafting method* of "Shorts with Broad Bottoms" (pp. 118–119) and "Waistbelt for Uniform Shorts" (p. 119) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (full length 51, inside leg 23, waist 76, seat 92, bottom 82 cm) with a 4 cm belt ('as to taste'), 3 cm seat rise and 4.5 cm belt overlap.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0024)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = full length − belt width + 1.5; 2-1 = inside leg + 1; 3-2 = ½ bottom − 2.5; 4 below 3 | as written; the leg is straight 3→4 | — |
| 2 | 5-3 = ¹⁄₁₂ seat (towards the side); 6 above 5 on the waist line; join 6-0 | as written | — |
| 3 | 7-6 = ¼ waist + 9; side seam 7-2 | curve 7→2, then straight 2→1 | — |
| 4 | 8-6 = ¹⁄₁₂ seat; 9 midway 7-8; pleats 4.5 at 8 and 3.25 at 9 | pleat lines 10 cm long; the fold marks 4.5 and 3.25 cm beyond each line | Which way do the pleats fold? |
| 5 | 10-5 = ⅙ seat; 11-5 = ½ 3-5 + 0.75; fork 10-11-3 | as written | — |
| 6 | Pocket 12-7 = 3; 13-12 = ⅛ seat + 4 | marks on the side seam | — |
| 7 | Back: 14-3 = 5; 15-4 = 5; 16-3 = 2; join 16-10 to 17 (waist line), 18-17 = 2.5–4; 19-18 = 1.5 | seat rise parameter; back fork 14→10 curved, centre back 10→19 straight | — |
| 8 | 20-19 = ¼ waist + 5 (coincides with 7); side 20-2 | 20 where the circle round 19 meets the waist line | — |
| 9 | Darts 2 cm at 21, 22 (thirds of 19-20) | 10 cm long, square to the waist | Dart length is not given. |
| 10 | Inturns 5 cm below 1-4 and 1-15 | 5 cm added | — |
| 11 | Waistbelt (canvas): 1-0 = ½ waist + 0.75; 2-1 = 3-0 = belt width; 4-3 = 1.5; 5-3 = ⅙ waist; 6-4 = 1; 7-0 = 1; 8-0 = 5-3; overlap 9-10 4–5 cm outside 1-2; 11 at 7.5 from 1-2; 4 cm inlay outside 7-6 | drafted as written, cut a pair; buckle straps not drafted | Is the belt cut in cloth over the canvas? |
