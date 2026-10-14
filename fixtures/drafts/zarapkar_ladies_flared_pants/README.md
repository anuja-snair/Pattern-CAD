# Ladies' flared pants — internal prototype draft (SPIKE-020)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0025). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`ladies_flared_pants.draft` encodes the *drafting method* of "Ladies Flared Pants" (pp. 140–141), measures p. 136, waistbelt p. 34 from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Ladies' Pants measures with the book's 76 cm bottom.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0025)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = full length − belt + 1; 2-1 = inside leg + 1; 3-1 = ¼ bottom; 4-2 = 3-1 | as written | — |
| 2 | 5-4 = ⅙ seat − 1; join 5-1; 6-5 = ¼ seat; 7-0 = 6-2; 8-6 = 2; join 7-8 | side 5→1 straight below the fork | — |
| 3 | 9-8 = ¹⁄₁₂ seat; 10-5 = 9-8; 11-7 = ¼ waist + 1.5; side 11-10-5 | 9 on the centre line 8-7 | — |
| 4 | 12-8 = ¹⁄₁₂ seat − 2.5; 13-8 = ½ + 0.75; fork 7-9-13-12; 14-3 = 3-1; 15-12 = 2; 16-15 = ⅛ seat; shape 12-16 | inseam 14→16→12 | — |
| 5 | Back: 17-12 = ¹⁄₁₂ seat − 2.5; 18-15 = 4; 19-14 = 2.5; 20-18 = ⅙ seat; 21-8 = ⅙ seat | 21 on the centre line | — |
| 6 | Join 15-21 to 22-23, 23-22 = 2.5; 24-17 = 1.25; fork 21-12-24 | the back fork passes through the front's 12 | — |
| 7 | 25-23 = ¼ waist + 4; 26-21 = ½ seat + 4 − (9-10); side 25-26-5 | 26 on the side line 11-10 | — |
| 8 | Darts 2 × 9 cm at 27, 28; 29-11 = ⅙ seat side opening; inturns 6.5–9 | as written | — |
| 9 | Fly and cut pocket pieces (layout) | not drafted | — |
