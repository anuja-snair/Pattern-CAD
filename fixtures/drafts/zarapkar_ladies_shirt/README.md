# Ladies' shirt — internal prototype draft (SPIKE-017)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0022). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`ladies_shirt.draft` encodes the *drafting method* of "Ladies' Shirt" (pp. 101–102) with the full sleeve with fullness at the cuff (p. 59, sleeve No. 22) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 87, waist length 36, full length 61, shoulder 16.5, sleeve with shoulder 68.5 cm) with stand 2, facing 4 (Shakespeare collar), cuff 5 and hem turning 4.5 cm. The book's waist (68 cm) is not used.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0022)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Front: line 0-3 at 1.5–2 cm from the edge A-B; 4 or 6.5 cm outside A-B for the collar | stand and facing are parameters; the facing fold is marked | — |
| 2 | 1-0 = ⅛ chest + 6.5; 2-0 = waist length + 2; 3-0 = full length + 2; 4-0 = 5-0 = ¹⁄₁₂ chest + 1 | as written | — |
| 3 | 6-0 = shoulder + 1; 8-6 = 2.5; 9-7 = 2.5; 10-1 = ¼ chest + 4; 12-11 = 2; 13-3 = ¼ chest + 5 | scye 8→9→10; side 10→12→13 | — |
| 4 | 14-2 = ⅛ chest, 2 cm dart ⅙ chest long both sides; 15-10 = ⅛ chest + 1.5, 2 cm dart towards the bust | fish dart at the waist; side dart aimed at the waist dart line | The side dart tip falls inside the waist dart — shorten? |
| 5 | Back: 1-0 = ⅛ chest + 6.5; 5-4 = 2; neck 0-5; except 9 | back scye 8→10 without 9 | — |
| 6 | Round bottom (X-13 = ⅙ chest) | not encoded (straight bottom) | — |
| 7 | Sleeve: see p. 59 | sleeve No. 22: crown of p. 46, length = sleeve with shoulder − shoulder + 1.5 + 2 (fullness) − cuff width; 10-3 = 2; underarm hollow 1.5 at 12; opening mark ⅛ chest + 1.5 from 10; cuff not drafted. Head 40.8 cm for a 43.4 cm armhole | Which p. 59 sleeve is meant, and the cuff size? |
| 8 | Collar | not drafted (a Shakespeare collar can be mixed in from the men's shirt) | — |
