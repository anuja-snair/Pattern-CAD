# Ladies' pants — internal prototype draft (SPIKE-020)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0025). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`ladies_pants.draft` encodes the *drafting method* of "Ladies' Pants" (pp. 136–137) with the waistbelt of p. 34; lengths of p. 139 from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (full length 102, inside leg 74, waist 68, seat 92, bottom 46, belt 4 cm) with mid-range choices.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0025)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = full length − belt + 1; 2-1 = inside leg + 1; 3-2 = ½ 2-1 − 5 | as written | — |
| 2 | 4-2 = ¼ seat + 1.5; 5 above 4; 6-4 = 2; join 5-6; 7-6 = ⅙ seat; 8-6 = ¹⁄₁₂ seat − 1.5; 9-6 = ½ 8-6 | 7 on line 6-5; fork 8→9→7 | — |
| 3 | 10-5 = ¼ waist + 4–5 (pleat) + 1.5; 11-5 = ¹⁄₁₂ seat; 12-11 = pleat; 13 midway | pleat parameter; pleat lines 12 cm | — |
| 4 | 14-4 = ¹⁄₁₂ seat; 15 on the side; 16-4 = ¹⁄₁₂ seat (crease); 17 knee, 18 bottom | as written | — |
| 5 | 21-18 = 22-18 = ¼ bottom; 23-8 = 2; join 23-21 (19 at the knee); 20-17 = 19-17; side 10-15-20 neglecting 2 | inseam 21→19→8; side 10→15→20→22 | — |
| 6 | Back: 27-8 = 5; 28-19 = 29-21 = 1.5; 30-28 = 8 to 19 | 30 on line 28-27 at the front's inseam length from 28 | — |
| 7 | 31 midway 8-6; 32-4 = ¼ waist + 4; join 31-32 to 33-34, 34-33 = 3.25–4 | 32 straight up from 4; seat rise parameter | — |
| 8 | Fork 34-35-30; 36-34 = ¼ waist + 5; darts 2 cm, 12.5–14 long at 37, 38 | 35 on the bisector at 31; darts 13 cm | — |
| 9 | 41-15, 42-20, 43-22 = 1.5; side 36-41-42-43 | as written | — |
| 10 | Slanting pockets parallel to 10-15 | pocket marks on the side seam | — |
| 11 | Lengths (p. 139: shorts, bermuda, capri…) | use the full length and inside leg measured on the person | — |
