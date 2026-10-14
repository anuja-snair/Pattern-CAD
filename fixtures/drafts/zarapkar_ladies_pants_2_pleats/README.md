# Ladies' pants with 2 pleats — internal prototype draft (SPIKE-020)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0025). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`ladies_pants_2_pleats.draft` encodes the *drafting method* of "Ladies' Pants With 2 Pleats" (p. 138) on the "Ladies' Pants" (pp. 136–137) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Ladies' Pants example.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0025)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = ¼ waist + 7.5 (4 and 2.5 pleats + 1.5) | front waist 5→10 | — |
| 2 | 2-0 = ¹⁄₁₂ seat; 3-2 = 4 (pleat); 4 midway 2-3; 5 midway 3-1; 2.5 cm pleat at 5 | pleats at 11-12 and centred on q5 | — |
| 3 | Other proportions as p. 136 | see the Ladies' pants README | — |
