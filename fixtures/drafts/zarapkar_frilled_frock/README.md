# Frilled frock — internal prototype draft (SPIKE-015)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0020). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`frilled_frock.draft` encodes the *drafting method* of "Frilled Frock" (p. 79) with the bodice of the "Umbrella Frock" (p. 77) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 56, bodice length 21.5, full length 56, shoulder 12 cm); a 5 cm bottom frill and 4 cm hem turning are chosen only so the example runs. The book's waist (53.5 cm) is not used by the draft.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0020)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Bodice: see p. 77 | the Umbrella frock bodice (see its README) | — |
| 2 | Yoke (designed cloth) and frills at the yoke | not encoded: the book places them on the joined bodice (fig. 2) without dimensions | Give the yoke shape and frill widths. |
| 3 | Peter pan collar (p. 65) | not encoded | — |
| 4 | 2-0 fold; 1-0 = 3 cm; 2-1 = skirt length without frill + 1.5 | skirt length = full length − bodice length − frill width | Is the bottom frill width an input? |
| 5 | 3-0 = half chest; shape 1-4-3 | waist curve 1→3 leaving the fold square; gathered into the bodice | — |
| 6 | 5-2 = 3-0 + 5; 6-3 = 2-1 or less 1.5; 7-2 = ¼ chest; bottom 7-6 | 6 on line 3→5 at (2-1) − 1.5 cm; hem curve 6→7, straight 7→2 | — |
| 7 | 3 to 5 cm below 2-7-6 | hem turning parameter (3–5 cm) | — |
