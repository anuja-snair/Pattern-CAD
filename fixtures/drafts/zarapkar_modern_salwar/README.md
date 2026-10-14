# Modern salwar — internal prototype draft (SPIKE-018)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0023). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`modern_salwar.draft` encodes the *drafting method* of "Modern Salvar" (pp. 114–115), measures of the "Plain Salvar" (p. 113) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (full length 75, seat 70, bottom round 30 cm) and no extra kali looseness.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0023)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Waist piece fold 1-0: 1-0 = ⅙ seat + 2.5; 2-0 = ¼ seat + 1.5 | cut two on the fold; 5 cm casing added at 2-0 | — |
| 2 | Side piece fold 5-4: 5-4 = full length − (1-0) + 2.5; 6-4 = ½ bottom − 2.5 | cut two on the fold | — |
| 3 | Kali: 9-8 = 5-4; 10-8 = ⅓ seat or more | looseness parameter added to ⅓ seat | — |
| 4 | 11 below 10: 11-10 = ¼ seat + 10 − (1-0) + 1.5; 12-11 = 5; 13-9 = 4; shape 11-13 | slanted edge as the plain salwar kali: curve from 11 onto line 12-13 | — |
| 5 | Gathers at 10-8-15 onto the waist piece; inturns 14-14 separate | not drafted (no dimensions) | — |
