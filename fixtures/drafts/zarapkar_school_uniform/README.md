# School uniform — internal prototype draft (SPIKE-015)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0020). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`school_uniform.draft` encodes the *drafting method* of "School Uniform" (p. 84) with the skirt of "Pleated Skirt - 1" (pp. 37–38) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 60, bodice length 30, full length 68.5, shoulder 12.5 cm) and a 4.5 cm hem turning.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0020)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Four-layer fold at 2-0 and 5-0 | front and back on the centre fold, separated along the shoulder 3-7 | — |
| 2 | 1-0 = ⅛ chest + 7.5; 2-0 = bodice length + 1.5; 3-0 = ¹⁄₁₂ chest + 2.5; 4-0 = ⅛ chest + 2.5 | as written; broad neck 4→3 | — |
| 3 | 5-0 = shoulder + 1; 7-5 = 1.5; 8-6 = about 3; 9-1 = ¼ chest + 4 | scye 7→8→9 (front); back scye 7→16→9 with 16 2 cm from the corner | Back point 16 is not given — 2 cm? |
| 4 | 11-10 = 1.5; 12-2 = 1.5; bottom 12-11 | as written; back bottom straight 11→2 | — |
| 5 | 13-12 = ¹⁄₁₂ chest + 1.5; 14-13 = about ⅛ chest; 1.5 cm dart | front and back darts 1.5 cm wide, ⅛ chest long | — |
| 6 | 15-0 = ⅛ chest (back neck) | as written; back opening marked down the fold | — |
| 7 | Skirt: any pleated skirt, round 2.5–3 × waist | Pleated skirt 1 with the bodice's waist seam as its waist and 2.75 × that as the bottom | Which pleated skirt and fullness? |
| 8 | Belt (twice the chest) and loops; pocket | not encoded | — |
