# Plain skirt — internal prototype draft (SPIKE-007)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0012). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`plain_skirt.draft` encodes the drafting method of "Plain Skirt" (pp. 36–37) and
"Waistbelt on single piece" (p. 34) from K. R. Zarapkar & A. K. Zarapkar, *Zarapkar
System of Cutting* (Navneet/Gala). Front points are `f*`, back points `k*` (the book
numbers both 0–10), waistbelt points `w*`. No book text, diagrams or scans are in
this repository.

`inputs_book_example.json`: the book's measures (waist 66, seat 92, belt width 4 cm),
full length 50 cm (the book gives 40–50 cm) and a 4.5 cm belt overlap (p. 34: 4–5 cm).

## Interpretations for the Pattern SME to confirm (SME-0012)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 3-1 = length less beltwidth + 1 cm | (full length − belt width) + 1 cm, as in the trouser and four gore drafts | Same reading? |
| 2 | "5 is located at 17.5 cm from 4 and ¼ seat less 1.5 cm (front) / plus 4 cm (back) from 2" | 5 is 17.5 cm from 4 on the vertical line that is that width from the centre line (a point on the seat line cannot also be 17.5 cm from 4) | Is that the intended construction? |
| 3 | "Join 4-5 and produce to 6. 6-4 = 3 to 1 + 1.5 cm" | 6 on line 4→5 extended, (3-1) + 1.5 cm from 4 | — |
| 4 | 7-1 = ¼ waist + 1 cm (front); back = front + 5 cm | 7 on the top line 0-4 at that distance from 1 | Measured to the top line, as drawn? |
| 5 | "Shape 7-5, 1-7 and 3-6" | waist 1→7 leaves 1 square to the fold; hip curve 7→5 joins line 5-6 smoothly; hem 6→3 arrives square to the fold | Accept the curves (A-0009)? |
| 6 | Back darts: "divide 1-7 in three … width half of 8-7, length 10 cm" | 9 and 10 at thirds of the straight line 1-7; each dart (8-7)/2 = 2.5 cm wide, 10 cm long, square to the waist line; back waist drawn straight between dart legs | Square to the waist or parallel to the centre back? Should the back waist be shaped too? |
| 7 | 8-1 = ¼ waist + 1 cm | measured along the straight line 1-7 | — |
| 8 | Seam allowance (p. 24 note 6) and inturns (p. 37: 5 cm) | 1 cm included on waist and side; 5 cm hem inturn added; none on the fold | — |
| 9 | x-7 = ⅙ seat, side opening | mark on the back side seam ⅙ seat from 7 along the sewing line | Front side too? |
| 10 | "Fold at 3-0" | front and back each one piece on the fold | — |
| 11 | Waistbelt (p. 34) | as the four gore skirt: waist + overlap long, belt width wide, 1 cm added all round | Cut double width and folded? |
