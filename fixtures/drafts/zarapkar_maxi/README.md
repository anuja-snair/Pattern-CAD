# Maxi — internal prototype draft (SPIKE-017)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0022). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`maxi.draft` encodes the *drafting method* of "Maxi" (pp. 103–104) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 80, bodice length 35.5, maxi length 127, shoulder 16.5 cm) with front dart 2, inlay 2 and belt width 3.5 cm. The book's waist (64 cm) is not used.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0022)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Four-layer fold at 2-0 and 5-0 | front and back bodices on the centre fold, separated along the shoulder | — |
| 2 | 1-0 = ⅛ chest + 6.5; 2-0 = bodice length; 3-0 = ¹⁄₁₂ chest; 4-0 = ⅛ chest | as written; neck 4→3 'as desired'; the collar neckline of fig. 4 is not encoded | — |
| 3 | 5-0 = shoulder + 1; 7-5 = 2; 8-6 = 2.5; 9-1 = ¼ chest + 4 | scye 7→8→9 | — |
| 4 | 11-10 = 1.5; 12-11 = 2 (for the dart at 17); 13-2 = 2; bottom 13-12 | as written | — |
| 5 | 14 midway 6-1; 16-14 = ¹⁄₁₂ chest; dart 1.5–2 at 15; 17-9 = ⅛ chest; dart 17-16 | waist dart 15→16 (parameter) and side dart 17→16 (2 cm, from the 2 cm at 12) | — |
| 6 | Yoke: 18-12 = 5; 19-13 = 7.5; shape 19-18 | drawn as a style line on the front | Is the yoke cut as a separate piece? |
| 7 | Back: 20-0 = 2.5; scye 7-21-9; 22-2 = ¹⁄₁₂ chest, 1.5 cm dart | 21 on the bisector 2 cm from 6; dart 7 cm long | Point 21 and dart length? |
| 8 | Skirt: 1-0 = 2.5; 2-1 = skirt length + 1; 3-1 = 12 to 13 less the dart | skirt length = maxi length − bodice length; 3 on the top line at that distance from 1 | — |
| 9 | 4-2 = ½ chest + 6.5; 5-3 = 2-1; 6 midway 2-4; bottom 6-5; 4 cm inturn | as written; skirt cut two on the fold | — |
| 10 | Belts ¾ chest × 3–4 cm | two belts, cut double width, 1 cm added | — |
| 11 | Sleeves 'as to taste' | none drafted; a sleeve can be mixed in | — |
