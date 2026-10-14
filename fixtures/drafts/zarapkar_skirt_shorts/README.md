# Ladies' skirt shorts — internal prototype draft (SPIKE-019)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0024). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`skirt_shorts.draft` encodes the *drafting method* of "Ladies' Skirt Shorts" (pp. 120–121) and "Waistbelt on single piece" (p. 34) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (full length 40, waist 58, seat 72, belt width 4 cm) and a 4.5 cm belt overlap.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0024)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Front: line 0-1-2 at 2.5 cm from the selvedge | the side seam is the line 0-1-2; the 2.5 cm beyond it is not drafted | Is the 2.5 cm a side inlay? |
| 2 | 1-0 = ¼ seat + 7.5 − belt + 1; 2-0 = full length − belt + 1 + 1 | as written | — |
| 3 | 3-1 = ¼ seat + 19.5 (3 looseness, 6.5 and 10 for pleats); 4-0 = 3-1 − 1.5; join 4-3 to 5 | as written; centre line 4→3→5 | — |
| 4 | 6-3 = ⅙ seat; 7-3 = ¹⁄₁₂ seat + 1; 8-3 = ½ 7-3 + 0.75; fork 6-8-7 | 6 taken along the centre line 3→4 | — |
| 5 | 9-5 = 7-3; 10-9 = 1.5; shape 5-10; join 7-9 | inseam 10→7; bottom 13→5 straight, 5→10 curved | — |
| 6 | 11-4 = ¼ waist + 18.5; 12-1 = ¹⁄₁₂ seat; 13-2 = 2; side 11-12-13 | as written | — |
| 7 | 14-4 = 1; 15-14 = 6.5 (pleat); 16 midway 15-11; 17-16 = 18-16 = 5 (pleat) | pleat lines squared down from 14, 15, 17, 18 | — |
| 8 | 19-11 = ⅙ seat − 2.5, side opening | mark on the side seam | — |
| 9 | Back: 20-7 = 21-9 = 4; 22-21 = 10-9; 23-7 = 2; 24-4 = 2; 23-24 produced 2.5 to 25 | 23 read as 2 cm right of 7 on the fork line; back fork 20→23→25 shaped like the front's (corner 23) | Where exactly is 23? |
| 10 | 26-25 = ¼ waist + 20.5; 27-13 = 2.5; 28-12 = 3; side 26-28-27 | 26 where the circle round 25 meets the waist line | — |
| 11 | Pleats 29-30 (6.5) and 31-32 (10); 31-30 = 17-15; lines square to 11-4 | pleat lines vertical down to the hem | — |
| 12 | 34-26 = ¹⁄₁₂ seat; 35-34 = 7.5; 2.5 cm dart | as written | — |
| 13 | Inturns 5 cm; waistbelt (p. 34) | 5 cm added at the hems; straight belt with overlap | — |
