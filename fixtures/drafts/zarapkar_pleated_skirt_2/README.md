# Pleated skirt 2 — internal prototype draft (SPIKE-014)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0019). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`pleated_skirt_2.draft` encodes the *drafting method* of "Pleated Skirt - 2" (pp. 38–39, points up to 7 from Pleated Skirt - 1, p. 38) and "Waistbelt on single piece" (p. 34) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (waist 60, length 40, bottom 180, belt width 4 cm), a 4.5 cm hem turning and a 4.5 cm belt overlap (both 4–5 cm in the book).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0019)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Points up to 7 (p. 38) | as Pleated skirt 1: 3-0 = ¼ bottom + 1.5 cm, 5 is 3.25 cm in from 3, waist curve 1→5, hem 7→6→2 | See Pleated skirt 1 items 2–7 |
| 2 | Width of pleat (p. 38) | pleat = (chord 1-5 − (¼ waist + 1.5 cm)) ÷ 2; the example gives 13.4 cm against the book's 12.5 cm (the book's 25 cm is rounded down from 26.75 cm) | Accept the computed pleat, or keep 12.5 cm and leave the extra at the side? |
| 3 | 8-1 = 3.25, 9-8 = pleat, 10-9 = 6.5, 11-10 = pleat | marks along the waist sewing line from 1 | — |
| 4 | 12-5 = ⅙ waist, side opening | mark on the side seam from 5 | — |
| 5 | Seams, turning and waistbelt | as Pleated skirt 1 | — |
