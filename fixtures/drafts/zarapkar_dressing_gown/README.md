# Dressing gown — internal prototype draft (SPIKE-022)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0027). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`dressing_gown.draft` encodes the *drafting method* of "Dressing Gown" (pp. 188–190) with the S. B. Coat sleeve (p. 178) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: chest 92 cm, full length 106 cm, waist length 42 cm, half back 19 cm, shoulder 21.5 cm, sleeve with shoulder 82.5 cm; choices pocket drop 9 cm. Each step's reading is also noted beside it in the draft file.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0027)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | p. 190 | 53-42 = about 8.5 to 10 cm (lower pocket centre below the waist). | — |
| 2 | p. 24 note 6 | 1 cm seam allowance is included in all the drafts. | — |
| 3 | p. 188 | scale = 1/3 chest + 15 cm. | — |
| 4 | Sleeve | the page names none: the S.B. coat two-piece sleeve (p. 178) | Which sleeve should the gown have? |
| 5 | Shawl collar / belt | as drafted on the front; belt not drafted | Belt size? |
