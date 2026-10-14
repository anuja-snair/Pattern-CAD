# Fit knicker — internal prototype draft (SPIKE-018)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0023). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`fit_knicker.draft` encodes the *drafting method* of "Fit Knicker" (p. 108), drafted as the "Plain Knicker" (pp. 107–108) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's seat (72 cm) and full length (28 cm). The book's waist (66) and thigh round (36 cm) are listed but not used by the method.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0023)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Drafted as the Plain Knicker | see that README for the shared points | — |
| 2 | 2-0 = full length + 4 | as written | — |
| 3 | 9-2 = 2.5; shape 9-8 and 9-14 | the leg bottoms rise 2.5 cm to the side (pf9; the book's 9), front 8→9 and back 14→9 | — |
| 4 | Elastic 1.5 cm in separate casings at 4-0-13 and 8-9-14 | 1 cm included on the waist and legs; the casing strips are not drafted (width not given) | Casing strip width and length? |
| 5 | Side seam | 1 cm added at the side, as the plain knicker | — |
