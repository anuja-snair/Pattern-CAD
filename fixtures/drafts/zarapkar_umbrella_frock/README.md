# Umbrella frock — internal prototype draft (SPIKE-015)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0020). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`umbrella_frock.draft` encodes the *drafting method* of "Umbrella Frock" (p. 77, measures p. 75) and "Umbrella Skirt" (pp. 40–41) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Plain Frock measures from p. 75 (chest 60, bodice length 25, full length 66, shoulder 14 cm), which p. 77 refers to.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0020)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Back: line 0-1-2 about 1.5 cm from the edge | 1.5 cm button stand beyond the centre back; back cut as a pair; centre back marked | Is the stand cut on, or is a separate facing used? |
| 2 | 1-0 = ⅛ chest + 6.5; 2-0 = bodice length + 1.5; 3-0 = 2; 4-0 = ¹⁄₁₂ chest | as written; neck curve 3→4 | — |
| 3 | 5-0 = shoulder + 1; 7-5 = 1.5; 8-1 = ¼ chest + 4; 10-9 = 1 | shoulder 4→7; scye 7→8 curved; side 8→10 | — |
| 4 | 11-2 = ¹⁄₁₂ chest + 1.5, 1 cm dart (back); 25-19 = ⅛ chest, 1 cm dart (front) | darts 1 cm wide, 7 cm long, squared up from the waist | The dart length is not given — 7 cm? |
| 5 | Front on the fold 15-16: 14-12 = ¼ chest + 4; 17-15 = ¹⁄₁₂ chest; 18-15 = ¹⁄₁₂ chest + 1 | as written; neck 18→17 | — |
| 6 | 20-15 = shoulder + 1; 22-20 = 2; 23-21 = about 2.5 | front shoulder 2 cm drop; scye 22→23→12 | — |
| 7 | 19-16 = 1.5; 24-13 = 1 | front waist dips 1.5 cm at the centre; side 12→24 | — |
| 8 | Keep 2 cm outside 8-10 and 12-24 for inlays | 2 cm added outside the side seams (the side edges are the sewing lines) | Is the 1 cm seam in addition to the 2 cm inlay? |
| 9 | Skirt: see p. 40, keep 1-0 = ⅙ waist + 1 cm | the skirt's waist sewing line is made equal to the bodice's waist seam (68 cm in the example); no separate waist measure is asked | Accept matching the bodice instead of ⅙ waist + 1 cm (which needs a waist measure p. 75 does not give)? |
| 10 | Skirt length | full length − bodice length + 1.5 cm, one-eighth on an eight-layer fold, 2 cm hem | Where does the back opening continue into the skirt? |
