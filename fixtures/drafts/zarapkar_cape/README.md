# Cape — internal prototype draft (SPIKE-018)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0023). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`cape.draft` encodes the *drafting method* of "Cape" (pp. 106–107) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (neck 32, bust 80, full length 45, shoulder 16.5 cm) with a 3 cm stand and a plain front.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0023)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Fold at 0-2; 1-0 = ⅛ bust + 6.5; 2-0 = full length + 1.5 | as written; back on the fold, fronts cut as a pair | — |
| 2 | 3-0 = ⅙ neck + 0.75; 4-0 = ⅙ neck + 1.5 (front neck); 5-0 = 2 (back neck) | as written | — |
| 3 | 6-0 = shoulder + 1.5; 7, 8 below 6; 9-6 = 2; join 3-9 | as written | — |
| 4 | 10-6 = 2.5; 11-1 = ¼ bust + 9; join 10-11, extend to 12; shape 9-11 | 10 is 2.5 cm out from 6 on the top line; the drape 9→11 is a gentle curve | Is 10 outwards (left) of 6? |
| 5 | Shape 8-12 with 9-8 as radius | 12 where line 10-11 meets the circle of radius 9-8 round 9; hem arc through three points on that circle | — |
| 6 | 2–4 cm outside 4-2 for buttoning | button stand parameter on the fronts | — |
| 7 | Pointed front: 13-2 = 5 | front point parameter (0 = plain front) | — |
| 8 | Collar | not encoded | — |
| 9 | Seams and hem | 1 cm included; 2 cm hem added (not given) | Hem turning? |
