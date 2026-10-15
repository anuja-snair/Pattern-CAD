# Nehru jacket — internal prototype draft (SPIKE-022)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0027). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`nehru_jacket.draft` encodes the *drafting method* of "Nehru Jakit" (pp. 170–172) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: chest 64 cm, full length 42 cm, waist length 28 cm; choices shoulder slope 2.5 cm, overlap 2.5 cm. Each step's reading is also noted beside it in the draft file.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0027)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | p. 171 | 11-9 (and 31-29) = 2.5 to 3 cm (shoulder slope). | — |
| 2 | p. 172 | right side front keeps 2.5 cm extra outside 25-26-28 (overlap). | — |
| 3 | p. 24 note 6 | 1 cm seam allowance is included in all the drafts. | — |
| 4 | Sleeveless; stand collar and pockets | no sleeve (built in as sleeveless); collar and pockets not drafted | Should the Nehru shirt's stand collar be added? |
