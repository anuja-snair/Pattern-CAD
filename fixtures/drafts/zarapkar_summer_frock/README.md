# Summer frock — internal prototype draft (SPIKE-015)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0020). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`summer_frock.draft` encodes the *drafting method* of "Summer Frock" (p. 82) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 50, full length 45 cm), a 2.5 cm top rise (2.5–3 cm) and a 2.5 cm suspender width (not given in the book).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0020)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Fold at 3-2; front and back alike | one piece cut two on the fold | Is the back the same as the front? |
| 2 | 1-0 = ¼ chest; 2-0 = full length + 1; 3-1 = 2.5–3 | 3 above 1 by the top-rise parameter | — |
| 3 | 4-3 = ¼ chest − 1; 5 below 4; 6-1 = ¼ chest + 4 | 4 level with 3; scye 4→6 through a point 2.5 cm from the corner 5 | Is 4 level with 3 or higher (the diagram shows it higher)? |
| 4 | 7-2 = 6-1 + 4; 8-7 = 2; shape 2-8 | side 6→8, hem curve 8→2 | — |
| 5 | 3 cm above 3-4, 4 cm below 2-8 for inturns | 3 cm top turning and 4 cm hem added; 1 cm seam included on the scye and side | How is the scye finished? |
| 6 | Suspenders at 4 or 9 (3 cm inside 4); length ¼ chest + 12.5 | mark 3 cm inside 4; suspender piece cut four, double width, 1 cm added | Suspender width and how many? |
