# Jodhpur coat — internal prototype draft (SPIKE-022)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0027). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`jodhpur_coat.draft` encodes the *drafting method* of "Jodhpur Coat" (pp. 180–182) with the S. B. Coat sleeve (p. 178) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: neck 40 cm, chest 92 cm, waist 82 cm, seat 96 cm, full length 76 cm, waist length 41 cm, half back 19 cm, shoulder 21.5 cm, sleeve with shoulder 80 cm; choices overlap 4 cm. Each step's reading is also noted beside it in the draft file.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0027)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | p. 181 | the right side front 51-52-54 is 4 cm beyond the left 46-47-48-50. | — |
| 2 | p. 24 note 6 | 1 cm seam allowance is included in all the drafts. | — |
| 3 | Front drawn to the left of the back, centre line 23-24-25 on the right (as the diagram) | as noted in the draft | — |
| 4 | Stand collar (p. 182) | drafted, centre back on the fold | — |
| 5 | Sleeve | the S.B. coat two-piece sleeve (p. 178) | Is the S.B. sleeve intended? |
