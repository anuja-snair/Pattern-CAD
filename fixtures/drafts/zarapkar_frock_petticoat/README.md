# Frock petticoat — internal prototype draft (SPIKE-015)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0020). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`frock_petticoat.draft` encodes the *drafting method* of "Frock Petticoat" (pp. 82–83) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 56, waist length 24, full length 52, shoulder 11.5 cm) and a 4.5 cm back neck depth (4–5 cm).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0020)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Four-layer fold at 3-0 and 7-0 | front and back on the centre fold, separated along the shoulder 4-9 | — |
| 2 | 1-0 = ¼ chest + 1.5 (deep scye); 2-0 = waist length; 3-0 = full length + 1.5 | as written | — |
| 3 | 4-0 = ¹⁄₁₂ chest + 2.5; 5-0 = ⅛ chest + 1.5; 6-5 = 4-0 − 1.5; join 4-6 | square neck 5→6→4 | — |
| 4 | 7-0 = shoulder + 1; 9-7 = 1.5; 10-8 = 2.5; 11-1 = ¼ chest + 4 | scye 9→10→11 (front), 9→18→11 (back) with 18 1.5 cm from the corner | Back scye point 18 is not given — 1.5 cm? |
| 5 | 12 below 11 at the waist; 13-3 = ¼ chest + 10; 14-13 = 2; shape 12-14, 3-14 | side 11→12 straight, 12→14 curved, hem 14→3 | — |
| 6 | 15-2 = ⅛ chest, 1 cm dart | front and back darts 1 cm, 7 cm long downwards from the waist line | Dart length and direction? |
| 7 | Back: 16-0 = 4–5; 17-16 = 6-5 | back neck parameter | — |
| 8 | Opening = 16 to 2 + 5 cm | marked down the centre-back fold | — |
| 9 | Neck, scye and bottom finished with hem, lace or piping | 1 cm included on every edge | — |
