# S.B. waistcoat — internal prototype draft (SPIKE-022)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0027). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`sb_waistcoat.draft` encodes the *drafting method* of "S. B. Waistcoat" (pp. 172–174) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: chest 92 cm, waist 80 cm, vest opening 30 cm, full length 60 cm, waist length 42 cm; choices back drop 5.5 cm, side drop 5.5 cm. Each step's reading is also noted beside it in the draft file.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0027)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | p. 173 | 6-5 = 4.5 to 6.5 cm (back length below the waist). | — |
| 2 | p. 173 | 14-13 = 5 to 6 cm plus 1.25 cm (side length below the waist). | — |
| 3 | p. 24 note 6 | 1 cm seam allowance is included in all the drafts. | — |
| 4 | p. 173 | 11-10 = 2 cm, or to taste. | — |
| 5 | 21 level with the back shoulder point 11 | as written in the draft comment | Confirm the front shoulder height. |
| 6 | Lining, pockets, buttons | not drafted | — |
