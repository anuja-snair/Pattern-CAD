# S.B. coat — internal prototype draft (SPIKE-022)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0027). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`sb_coat.draft` encodes the *drafting method* of "S. B. Coat" (pp. 175–178) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: chest 92 cm, waist 82 cm, seat 96 cm, full length 76 cm, waist length 41 cm, half back 19 cm, shoulder 21.5 cm, sleeve with shoulder 80 cm; choices gorge 6 cm, collar fall 4.5 cm, collar stand 3.5 cm. Each step's reading is also noted beside it in the draft file.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0027)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | p. 177 | 42-40 = 6 cm or to taste (gorge line beyond the neck). | — |
| 2 | p. 177 | 54-53 = 4 to 5 cm (collar fall at the centre back). | — |
| 3 | p. 177 | 56-53 = 3 to 4 cm (collar stand at the centre back). | — |
| 4 | p. 24 note 6 | 1 cm seam allowance is included in all the drafts. | — |
| 5 | Front and underarm darts | placed 2 cm inside the pocket edges as noted in the draft | Confirm dart positions and lengths. |
| 6 | Two-piece sleeve (woollen version, p. 178) | drafted; the cotton version is not encoded | — |
| 7 | Lining, facings, canvas | not drafted (the collar is drafted on canvas) | — |
