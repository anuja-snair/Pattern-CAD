# Boy's plain shirt — internal prototype draft (SPIKE-021)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0026). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`boys_plain_shirt.draft` encodes the *drafting method* of "Boy's Plain Shirt" (p. 164) with the plain full sleeve (p. 149) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 56, full length 37, shoulder 12.5, sleeve with shoulder 26 cm).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0026)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Back fold 0-1-2: 1-0 = ¼ chest; 2-0 = full length; 3-0 = ¹⁄₁₂ chest; 4-3 = 1.5; 5-0 = shoulder + 1; 7-5 = 1.5; 8-1 = ¼ chest + 2.5 | back scye 7→8 through a point 2 cm from the corner | — |
| 2 | Front: 10-8 = ¼ chest + 2.5; 11, 12 squared from 10; 13-11 = ¹⁄₁₂ chest; 14-13 = 4; 15-11 = ¹⁄₁₂ chest | 14 taken 4 cm below 13 | — |
| 3 | Join 14-15, produce 2.5 to 16; neck 13-16; 17-12 = 2.5; join 16-17, produce 1.5 to 18; bottom 9-18 | front edge 16→18; fronts cut as a pair | — |
| 4 | 19-11 = shoulder + 1; 21-19 = 1.5; 22-20 = 2.5; scye 21-22-8 | as written | — |
| 5 | Pocket 5 cm from 12; 4 cm inturns | pocket not drafted; 4 cm hem | — |
| 6 | Half sleeves with permanent turn-ups; open collar | p. 149 sleeve from sleeve with shoulder; collar not drafted | — |
