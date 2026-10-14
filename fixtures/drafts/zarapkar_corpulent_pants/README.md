# Corpulent pants — internal prototype draft (SPIKE-020)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0025). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`corpulent_pants.draft` encodes the *drafting method* of "Corpulent Pants" (pp. 133–135) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (full length 104, inside leg 71, waist 122, seat 114, knee 61, bottom 51 cm; disproportion 23 cm) with a 4 cm belt (not listed) and 7.5 cm hem turning.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0025)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Disproportion = waist − (seat − 15) | computed from the measures (no separate input); a normal figure gives 0 or less | Refuse or warn when the waist is not larger than the seat? |
| 2 | 1-0, 2-1, 3-2 as the pants; 4-2 = ¼ seat; 5 below 4 at the knee; 6-4 = 1.5 | as written | — |
| 3 | Join 5-6 produced to 7-8; 8-7 = ⅙ disproportion; 9-7 = ½ 8-7; join 6-9 to 10, 10-9 = 8-7 | 7 on the waist line; 8 and 10 beyond on lines 5-6 and 6-9 | — |
| 4 | 11-6 = ⅙ seat; 12-6 = ¹⁄₁₂ seat; 13-6 = ½ + 0.75; fork 9-13-12 | fork 12→13→11, then 11→10 straight | — |
| 5 | 14-9 = ¼ waist + 6.5 (5 pleat, 1.5 seams); join 14-8; 15-7 = ¹⁄₁₂ seat; 16-15 = 5 pleat; 17, 18 on 14-8 | waist 10→8→17→18→14 | — |
| 6 | 19 midway 12-2; 20 knee; 21 bottom; 22-20 = 23-20 = ¼ knee; 24-21 = 25-21 = ¼ bottom; 26-12 = 2 | inseam 24→22→12; side 14→2→23→25 | — |
| 7 | Pocket 4 below 14; opening ⅛ seat + 4 | marks | — |
| 8 | Back: 27-12 = 5; 28-22 = 2.5; 29-24 = 2.5; 30 = 27 − 1.25; 31-11 = 6.5; join 26-31 to 32-33, 33 2.5 above line 8-14 | 31 on the centre line 6-9 at 6.5 beyond 11; back fork 30→34→31 round the corner at 26 | Where is 34? |
| 9 | 35-33 = ¼ waist + 2.5 (on line 8-14); 36-35 = ¹⁄₁₂ seat; dart 1.5 × 10 | back side 35→2→23 then the front's 23→25 | — |
