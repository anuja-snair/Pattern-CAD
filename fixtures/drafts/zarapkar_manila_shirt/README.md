# Manila shirt — internal prototype draft (SPIKE-021)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0026). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`manila_shirt.draft` encodes the *drafting method* of "Manila Shirt" (pp. 158–160), measures p. 154, plain full sleeve p. 149 from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Half Open Shirt measures with the book's full length 68 cm, an 8 cm front extension and a 5 cm yoke curve.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0026)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Front: line 0-1-3 at 7.5–9 cm (open collar) or 5 cm (closed) from the edge | front extension parameter | — |
| 2 | 1-0 = ¼ chest − 1.5; 2-1 = ¼ chest (or waist length); 3-0 = full length | 2 taken as ¼ chest below 1 | — |
| 3 | 4-0 = ⅙ neck; 5-0 = ⅙ neck + 0.75; 6-0 = shoulder + 0.75; 7-1 = ¼ chest − 1.5; 8-6 = ¼ of 6-7 | shoulder 4→8 | — |
| 4 | 9-7 = about 3; 10-1 = ¼ chest + 5; 12-11 = 1.5; 13-3 = 10-1 + 1.5 | scye 8→9→10; side 10→12→13 | — |
| 5 | 14-2 = ¹⁄₁₂ chest + 1.5 (dart if required); 15-3 = 2; 16-15 = 17-5 = 1.5 | dart position marked only; stand line 17-16 | — |
| 6 | Back: 1-0 = front − 2.5; 6-0 = shoulder + 1; 5 midway; 8-6 = 1.5; shape 0-5-8 | plain back top joined to the yoke | — |
| 7 | Back yoke: 15–22 as p. 156; 23-16 = 4–6.5; shape 23-18; outer and inner pieces | yoke cut two on the fold | — |
| 8 | Front yoke (fig. 4), pockets with flaps, collars | not encoded (a collar can be mixed in) | — |
