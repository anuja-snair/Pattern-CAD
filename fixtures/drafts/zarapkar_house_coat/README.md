# House coat — internal prototype draft (SPIKE-017)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0022). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`house_coat.draft` encodes the *drafting method* of "House Coat" (pp. 99–101) with the ladies' sleeve (p. 59, points 3–9 from p. 46) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 87, waist length 37, full length 138, shoulder 16.5, sleeve length 38 cm) with mid-range choices: hem flare 22.5, stand 3.5, hem turning 3.5 cm. The book's waist (68 cm) is not used.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0022)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Front: line 0-3 at 8 to 10 cm from the selvedge | only the 3–4 cm button stand 16-17 is drafted; the rest of the selvedge allowance (facing) is not | Is the remaining 4–6 cm a cut-on facing? |
| 2 | 1-0 = ⅛ chest + 7.5; 2-0 = waist length + 2; 3-0 = full length + 2 | as written | — |
| 3 | 4-0 = 5-0 = ¹⁄₁₂ chest + 1; X-4 = nearly 5, join X-5 | front neck 5→4; X (the collar's break) is not encoded | Which collar does X-5 serve? |
| 4 | 6-0 = shoulder + 1; 8-6 = 2.5; 9-7 = 2.5; 10-1 = ¼ chest + 5 | scye 8→9→10 | — |
| 5 | 11 below 10; 12-11 = 2; 13-3 = ¼ chest + 20–25; 14-13 = 2 | side seam 10→12→14 curved; hem 14→3 | — |
| 6 | 15-10 = ⅛ chest + 1.5; 2 cm dart towards the bust | side dart, ⅙ chest long, horizontal | Dart length and angle? |
| 7 | Back: 5-4 = 2; neck 0-5; except 9, 6–14 as the front; 15-2 = ⅛ chest, 2 cm dart ⅙ chest long both sides | back scye 8→10 without 9; fish dart at the waist | The book says no darts at the waist but gives a back dart — keep it? |
| 8 | Sleeve: half or full (sleeve length 38 cm) | ladies' sleeve of p. 59 with the crown of p. 46, sleeve length + 1.5 cm, hem 5 cm narrower, 3 cm turning; head 40.4 cm for a 46.6 cm armhole | Which sleeve, and how is the 6 cm short head handled? |
| 9 | Belts at the side seams; collar; pockets | not encoded | — |
