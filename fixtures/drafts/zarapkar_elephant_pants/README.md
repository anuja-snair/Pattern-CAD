# Elephant pants — internal prototype draft (SPIKE-020)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0025). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`elephant_pants.draft` encodes the *drafting method* of "Elephant Pants" (pp. 131–132) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Pleated Pants measures of p. 125 (full length 104, inside leg 73, waist 76, seat 92, belt width 4 cm) — p. 131 refers to the measures of p. 129, a page missing from the provided scan — with the book's bottom 82 cm and mid-range choices.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0025)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = full length − belt + 1; 2-1 = inside leg + 1; 3-2 = ⅙ seat; 4-1 = ¼ bottom | as written; 5, 6 squared up from 4 | — |
| 2 | 7-6 = ⅙ seat; 8-7 = ¼ seat + 1.5; 9-0 = 8-2; 10-9 = 1.5; join 10-8 | 10 taken 1.5 cm in from 9 (towards the side) | Is 10 in from 9, or above it? |
| 3 | 11-8, 12-7 = ¹⁄₁₂ seat; 13-10 = ¼ waist + 1.5; side 13-12-7 | 11 on the centre line 8-10 | — |
| 4 | 14-8 = ¹⁄₁₂ seat − 2.5 or to taste; 15-8 = ½ 8-14; fork 10-15-14 | fork looseness parameter (0–2.5 cm) | — |
| 5 | 16-5 = 14-6 less 2–2.5; 17-5 = 16-5; 18-4 = 1-4; 20-14 = 2 | knee taper parameter; inseam 18→16→14, side 7→17→1 | — |
| 6 | Back: 21-14 = 6.5 or more; 22-16 = 3; 23-18 = 2.5; 24-8 = ⅙ seat | back fork parameter | — |
| 7 | Join 20-24 produced to 25-26, 26-25 = 2.5; 27-26 = ¼ waist + 4 | centre back 26→24 straight, fork 24→31 curved round the corner at 20 | — |
| 8 | 28-24 = ½ seat + 4 − (11-12 of front) | 28 on the side line 12-13 at that distance from 24 (the lower of the two crossings) | — |
| 9 | 29-27 = ¹⁄₁₂ seat − 1.5; 30-29 = ¹⁄₁₂ seat; darts 1.5 cm, ¹⁄₁₂ seat + 1.5 long | as written | — |
| 10 | 31-21 = 1; fork 26-24-31 | as written | — |
| 11 | Inturns 5–7.5 cm; pocket (p. 129) and waistbelt (p. 117) | hem turning parameter; pocket and belt not drafted (p. 129 missing; p. 117 belt not yet encoded) | — |
