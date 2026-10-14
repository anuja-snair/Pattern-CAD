# Nightie — internal prototype draft (SPIKE-017)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0022). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`nightie.draft` encodes the *drafting method* of "Nightie" (pp. 97–99) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 87, full length 97, shoulder 16.5 cm) with mid-range choices: chest ease 4.5, hem flare 17.5, back neck 7.5, hem turning 4.5 cm. The book's waist (68 cm) is not used.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0022)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Bodice length = ⅛ chest + 6.5 − 2.5 | front yoke depth 1-0 = that + 1.5 cm | — |
| 2 | Back fold 2-0: 1-0 = ⅛ chest + 7.5; 2-0 = full length + 1.5; 3-0 = ⅛ chest; 4-0 = 7.5 or to taste | back neck depth is a parameter (5–10 cm) | — |
| 3 | 5-0 = shoulder + 1; 7-5 = 2; scye 7-8-9; 9-1 = ¼ chest + 4–5 | 8 on the scye bisector 2 cm from 6 (not given) | Where is 8? |
| 4 | 10-2 = ¼ chest + 15–20; 11-10 = 2; bottom 2-11 | side 9→11, hem curve 11→2 | — |
| 5 | Front bodice fold 1-0; 2-0 = ⅛ chest; 3-0 = ⅛ chest; 4-0 = shoulder + 1; 6-4 = 1.5; 7-1 = 1.5 | as written; scye 6→5 drawn down; bottom 5→7 | — |
| 6 | Front skirt fold 9-8: 9-8 = full length + 1.5 − (1-0); 10-8, 11-9 = 10 cm gathers | as written; gathers fixed at 10 cm (or to taste) | Make the gather allowance a parameter? |
| 7 | 12-10 = ¼ chest + 4–5; 13-11 = ¼ chest + 15–20; 14-13 = 2; 15-12 = 2.5 | side 15→14; front skirt scye 16→15 | — |
| 8 | 16-10 = same as 1 to 6 | 16 is (shoulder + 1) from 10, the width of the yoke bottom; the top 8→16 is gathered onto it | Is '1 to 6' the yoke's width at the shoulder point? |
| 9 | Seams and turning | 1 cm included; 4–5 cm hem added; neck and scye finish not given | — |
