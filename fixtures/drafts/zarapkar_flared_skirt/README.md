# Flared (half circular) skirt — internal prototype draft (SPIKE-007)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0012). Commercial-use rights **pending** (R-0015).

`flared_skirt.draft` encodes "Flared Skirt" (pp. 41–42), proportions from the Umbrella
Skirt (p. 41) as the book directs, and "Waistbelt on single piece" (p. 34). The piece is
the unfolded pattern 1-3-4-5-6-2-1 (fig. 3, a quarter circle); "two pieces of size
1-3-4-5-6-2-1 are required". Arcs are drawn through points every 22.5°.

`inputs_book_example.json`: waist 66, full length 50, belt width 4 cm ("Measures: see
page 36") and a 4.5 cm belt overlap.

## Interpretations for the Pattern SME to confirm (SME-0012)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = ¼ waist plus 2.5 cm | waist radius r | **Check the arithmetic**: two quarter circles give a waist of π·r ≈ 0.785 × waist + 7.9 cm — equal to the waist only near a 37 cm waist; for the 66 cm example the sewn waist is about 59 cm (the book says it "should be equal to the length of waistbelt") |
| 2 | Length and inturn "see the Umbrella skirt" | 3-1 = full length − belt width + 1 cm; 2 cm hem inturn added | — |
| 3 | Seams | 1 cm included on the waist and both straight joins (1-3, 5-6) | — |
| 4 | Grain | along 1-3 ("centre front on straight grain", method 1 of five) | Which of the five cutting methods should be the default? |
| 5 | Pieces | quantity 2 (front and back); the four-joint layout (fig. 8) and one-piece cut (fig. 7) are not encoded | — |
| 6 | Side opening | not encoded (no position given) | — |
