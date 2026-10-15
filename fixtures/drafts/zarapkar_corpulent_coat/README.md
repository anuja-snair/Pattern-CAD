# Corpulent coat — internal prototype draft (SPIKE-022)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0027). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`corpulent_coat.draft` encodes the *drafting method* of "Corpulent Coat" (pp. 183–185) with the S. B. Coat sleeve (p. 178) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: chest 114 cm, waist 122 cm, full length 76 cm, waist length 46 cm, half back 22.5 cm, sleeve with shoulder 82 cm; choices scye rise 4.8 cm, lapel break 8 cm, pocket drop 8 cm. Each step's reading is also noted beside it in the draft file.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0027)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | p. 184 | 17-14 = 1/24 chest + 1 cm, or about 4.5 to 5 cm. | — |
| 2 | p. 185 | 44-25 = 8 cm or to taste (lapel break below the chest line). | — |
| 3 | p. 185 | 50 is about 7.5 to 9 cm below the waist line (pocket). | — |
| 4 | p. 24 note 6 | 1 cm seam allowance is included in all the drafts. | — |
| 5 | p. 183 | scale = 1/3 chest + 15 cm; proportionate waist = chest - 10 cm. | — |
| 6 | Sleeve | the page names none: the S.B. coat sleeve, length = sleeve with shoulder − half back − 3 cm (no shoulder measure is listed) | Which sleeve and length rule? |
| 7 | 53-26 = 6.5 (pocket cut) | 53 taken towards the back (on the scye bottom, as the diagram) | — |
| 8 | Front edge | 40→45 straight; 44 only locates 45 (2.5 cm out) | — |
| 9 | Close the dart 55-51-54 (moves the dart under the arm) | the front is drafted open with the dart from the hem to 51 and the pocket cut lines 53-52-51 marked; closing is left to the cutter | Should the draft show the closed (cutting) pattern? |
| 10 | Disproportion = waist − (chest − 10) | computed; at least 0 | — |
