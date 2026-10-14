# Flared frock — internal prototype draft (SPIKE-015)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0020). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`flared_frock.draft` encodes the *drafting method* of "Flared Frock" (p. 78) and "Flared Skirt" (p. 41) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 60, bodice length 25, full length 66, shoulder with sleeve 20 cm); the book's waist (56 cm) is not asked, see item 7.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0020)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Back on the fold 2-1-0: 1-0 = ⅛ chest + 7.5; 2-0 = bodice length + 1 | as written | — |
| 2 | 3-0 = ¹⁄₁₂ chest; 4-0 = 1.5; neck 4-3 | as written | — |
| 3 | 5-0 = ¼ chest + 4; 6, 7 squared down; 8-5 = 2 | as written | — |
| 4 | Join 3-8, produce to 9; 9-0 = shoulder with sleeve + 1 | 9 on line 3-8 at the horizontal distance shoulder-with-sleeve + 1 from 0 | Horizontal, or measured along the shoulder line? |
| 5 | Join 9-6; 10-7 = 1.5; join 10-6 | 9→6 is the cut-on sleeve edge (the arm opening); side 6→10; 1 cm included on every edge | How is the sleeve edge finished? |
| 6 | Front: use the back; 12-0 = ¹⁄₁₂ chest; 13-2 = 1.5; bottom 13-10; 14-12 = 15-13 = 2 cm stand | front cut as a pair with a 2 cm button stand; 1.5 cm darts at 11 front and back, 7 cm long | Dart length? |
| 7 | Skirt: as p. 41 with 1-0 = ⅓ waist + ¼ in | quarter circle cut two; the waist sewing line is made equal to the bodice's waist seam (60.6 cm in the example) so the join fits | Accept matching the bodice instead of the waist formula (the book's waist is 4.6 cm less than the bodice)? |
| 8 | Skirt length | full length − bodice length + 1 cm; 2 cm hem added | — |
