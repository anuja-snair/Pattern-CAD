# Kitchen apron — internal prototype draft (SPIKE-018)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0023). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`kitchen_apron.draft` encodes the *drafting method* of "Kitchen Apron" (pp. 105–106) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 72, waist length 30, full length 55 cm) with mid-range choices: strap 5.5, armhole shaping 3, waist strap 4.5 cm.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0023)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Fold at 3-0; 1-0 = ⅛ chest + 7.5; 2-0 = waist length − 4 (belt line); 3-0 = full length + 1.5 | as written | — |
| 2 | 4-0 = ¹⁄₁₂ chest + 1; 5-0 = 4-0 + 1; neck 5-4 | as written | — |
| 3 | 6-4 = 4.5–6.5; 7, 8 below 6; 9-7 = 2.5–4; scye 6-9-10; 10-2 = ¼ chest + 7.5 | 9 taken outwards (towards the side) from 7; bib side curve 6→9→10 | Is 9 outwards from 7? |
| 4 | 11-3 = 10-2 + 1.5; 12-11 = 2; 13-11 = 12.5; bottom 13-12 | side 10→12, rounded corner 12→13 | — |
| 5 | Round shape (13-14) option | not encoded | — |
| 6 | 15-10 = 4–5, strap mark | mark on the side from 10 | — |
| 7 | Piping round the border | no allowance on the apron edges | Is a 1 cm allowance needed under the piping? |
| 8 | Pocket 16-2 = 10; 17-16 = 10; 18-16 = 7.5; 19-17 = 6.5 | pocket cut on the fold, 2 cm turning at the top and 1 cm added round; placed 10 cm below 2 (not marked on the apron) | — |
| 9 | Straps 40 × 4.5–6.5 and 50 × 4–5 (with seam allowance) | two of each, widths tied to the strap parameters | Cut double width and folded? |
