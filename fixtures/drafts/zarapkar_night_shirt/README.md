# Night shirt — internal prototype draft (SPIKE-021)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0026). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`night_shirt.draft` encodes the *drafting method* of "Night Shirt" (p. 165) with the proportions of the "Boy's Plain Shirt" (p. 164) and the plain sleeve (pp. 149, 156) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 72, waist length 32, full length 58, shoulder 16.5, sleeve with shoulder 61 cm) and a 7 cm facing.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0026)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = ¼ chest; 2-0 = waist length; 3-0 = full length; 4-2 = 1.5; join 0-4 and extend to 5 | centre-back seam 0→4→5; back cut as a pair | The book allows a fold instead — then without the waist shaping? |
| 2 | Keep 6.5–7.5 cm outside 20-22 for facing | front extension parameter in place of the boy's 2.5 cm | — |
| 3 | Other proportions as the boy's plain shirt | see that README | — |
