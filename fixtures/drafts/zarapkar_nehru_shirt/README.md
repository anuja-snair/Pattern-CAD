# Nehru shirt — internal prototype draft (SPIKE-009)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0014). Commercial-use rights **pending** (R-0015).

`nehru_shirt.draft` encodes "Nehru Shirt" (pp. 166–167) with its stand collar, side
pocket lining and chest pocket, and the "Plain full sleeve" (p. 149) the book refers to,
from *Zarapkar System of Cutting*. Body `p*` (front and back drafted together), sleeve `s*`
shown unfolded (`m*` = mirrored front half), collar `c*`, pocket lining `l*`, pocket `q*`.

`inputs_book_example.json`: the book's measures (neck 38, chest 92, full length 90,
waist length 42, shoulder 22, sleeve with shoulder 80 cm) and chosen parameters: side
pocket 4 cm above the waist (4–5), 4 cm sleeve turn-up (1 or 4).

Checks: neck seam (front + back, both halves) 38.2 cm for a 38 cm neck; the collar's neck
edge is about 1 cm longer; the sleeve head is 3 cm longer than the armhole (sleeve ease).

## Interpretations for the Pattern SME to confirm (SME-0014)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 3-0 = full length + 2.5 cm | the 2.5 cm is taken as the hem, included | — |
| 2 | Men / boys alternatives (8-6 = 4 / 2.5–3 cm; 10-1 = ¼ chest + 5 / + 4 cm; 13-3 = +5 / +3 cm) | men's values | Should boys' sizes be a separate draft? |
| 3 | 9-7 = "about 2.5 cm" | 2.5 cm | — |
| 4 | Back scye 18-19-10 | point 19 has no measurement; the back armhole is drawn from 18 (leaving parallel to 6-7) to 10 | Position of 19? |
| 5 | Front opening 15-16 at 0.75 cm from 5-2, ¼ chest + 2.5 cm "or to taste" | internal cut line on the front (cut the upper layer) | — |
| 6 | Side pockets and slit (20, 21, 22) | marks on the side seam measured along the sewing line from 12 | — |
| 7 | Sleeve "taking 1 cm above point 4, shape front side 4-7-0" | front half shaped from 4 through 7 to 0; the 1 cm point is not used (a 1 cm straight edge does not take a 1 cm seam) | What does the 1 cm mean here? |
| 8 | Sleeve back side 4-6-5-0 | point 6 has no measurement; shaped from 4 to 5 (leaving and arriving vertically), then 5-0 straight | — |
| 9 | Sleeve length | sleeve with shoulder − shoulder + 2 cm (p. 148 gives "full sleeve from shoulder" 58 cm = 80 − 22) | — |
| 10 | Stand collar shapes 6-8-4 and 7-9-1 | 8 and 9 have no measurement; smooth curves square to the fold | Cut 2? Seam allowance? |
| 11 | Pocket lining (8-0, 9-5 "about") and chest pocket | 2.5 cm and 5 cm; pocket a plain rectangle, no allowances given | Pocket shape and allowances? |
| 12 | Seams | 1 cm included on body and sleeve (p. 24 note 6) | — |
