# Safari shirt — internal prototype draft (SPIKE-021)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0026). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`safari_shirt.draft` encodes the *drafting method* of "Safari Shirt" (pp. 161–162), measures p. 154, plain full sleeve p. 149 from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: chest 92, neck 38, waist length 42, full length 74, shoulder 22 cm (the Nehru shirt's measures, as p. 154 lists no waist length) with a 24 cm short sleeve and mid-range choices.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0026)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Front: line 0-1-3 about 4 cm from the edge | the front edge 15→16 is drafted from 14 and 1 as written | — |
| 2 | 1-0 = ¼ chest; 2-0 = waist length; 3-0 = full length; 4-0 = 5-0 = ¹⁄₁₂ chest; X-4 = 5-0 − 2.5; neck 5-4 through X | as written | — |
| 3 | 6-0 = shoulder + 1; 7-1 = ¼ chest − 1.5; 8-6 = ¼ of 6-7; 9-7 = 3.25; 10-1 = ¼ chest + 4–5 | scye 8→9→10 | — |
| 4 | 13-3 = 10-1 + 1.5; 14-3 = 2; 15-14 = 3.25; 16-1 = 2.5; join 15-16 | front edge and bottom | — |
| 5 | 17-4 = 2; crease 16-17; 18-5 = 4 or to taste; lapel 18-16 | lapel parameter; roll line marked | — |
| 6 | Pockets: chest 20-19 = ⅛ chest + 1.5 wide, height + 1.5; lower ⅛ chest + 2.5–4 wide, height + 2 | patch pockets drafted (lower width ⅛ chest + 3); placement marks | Pocket flaps? |
| 7 | Back: 5-4 = 2.5; 8-6 = 1.5; 14 midway 12-2; 15-14 = 16-14 = ⅙ chest; 1.5 cm dart | fish dart at the waist | — |
| 8 | Collar: 1-0 = ⅛ chest; 2-0 = ½ neck + 1; 4-3 = 3–4; 5-1 = ½ 3-1; 6-2 = 1.5; 7-6 = 3–4; shape 7-0 | collar point parameter; cut two on the fold | — |
