# Six piece saree petticoat — internal prototype draft (SPIKE-007)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0012). Commercial-use rights **pending** (R-0015).

`saree_petticoat.draft` encodes "Six Piece Saree Petticoat" (p. 43) from *Zarapkar
System of Cutting*. The cloth is folded twice (folds 0-1 and 1-3, four layers) and cut on
lines 4-6 and 8-10 into two centre gores (on the fold 0-1) and four side gores; the
casing (nefa) is cut separately on unfolded cloth.

`inputs_book_example.json`: the book's measures (waist 64, full length 96, casing width
4 cm) and an 11 cm casing extra (p. 43: 10–12.5 cm).

Check against the book: each piece is 1/6 waist + 4 cm wide at the top (2 × 4-0), so the
six pieces sewn with 1 cm seams give a top girth of about **waist + 13 cm** for the
example (book: 10–12.5 cm more than the waist), and the side seams of the centre and
side gores come out the same length.

## Interpretations for the Pattern SME to confirm (SME-0012)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = full length less casing width plus "about 5 cm" | 5 cm | — |
| 2 | The 5 cm "for seams at the waist and inturns at the bottom" | 1 cm included at the waist and on every side seam (p. 24 note 6), 4 cm included at the hem | How is the 5 cm split? |
| 3 | 2-0 = half waist plus 10 cm "or to taste" | fixed at 10 cm | Should it be a per-case choice, and in what range? |
| 4 | 7-6 = 1.5 cm; 9-4 and 10-2 = 1.5 cm | 7, 9 and 10 measured along the cut lines 6-4, 4-6 and 2-8 | Along the cut lines, or square from the top/bottom lines? |
| 5 | Pieces | centre gore = 0-4-7-1 on the fold 0-1 (hem 1-7 shaped), cut 2; side gore = 8-6-9-5-10 with the **waist at 8-6 and the hem 9-5-10** (it is drafted upside down, as the layout fig. 2 shows), cut 4 | Confirm the side-gore orientation |
| 6 | "Shape 1-7", "Shape 9-5 and 10-5" | smooth curves; 1-7 leaves 1 square to the fold | — |
| 7 | Grain | centre gore along the fold; side gores square down from 5 | — |
| 8 | Casing | waist + casing extra long, "about 10 cm" (10 cm) wide, no allowance stated | Allowances on the casing? |
| 9 | Front opening 10–12.5 cm, lace/frill | not encoded | — |
