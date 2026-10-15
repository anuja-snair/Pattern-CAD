# Double-breasted coat — internal prototype draft (SPIKE-022)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0027). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`db_coat.draft` encodes the *drafting method* of "Double Breasted Coat" (pp. 186–187) on the S. B. Coat (pp. 175–178) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: chest 92 cm, waist 82 cm, seat 96 cm, full length 76 cm, waist length 41 cm, half back 19 cm, shoulder 21.5 cm, sleeve with shoulder 80 cm; choices collar fall 4.5 cm, collar stand 3.5 cm, overlap 9.2 cm. Each step's reading is also noted beside it in the draft file.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0027)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | p. 186 | line 22-23-24 at 1/12 chest + 1.5 cm or to taste outside 26-28-30. | — |
| 2 | p. 177 | 54-53 = 4 to 5 cm (collar fall at the centre back). | — |
| 3 | p. 177 | 56-53 = 3 to 4 cm (collar stand at the centre back). | — |
| 4 | p. 24 note 6 | 1 cm seam allowance is included in all the drafts. | — |
| 5 | D.B. overlap ¹⁄₁₂ chest + 1.5 or to taste | overlap parameter (7–11 cm) | — |
| 6 | Collar | the S.B. collar on the D.B. neck (p. 187 fig. 2) | Confirm the peaked lapel and collar join. |
