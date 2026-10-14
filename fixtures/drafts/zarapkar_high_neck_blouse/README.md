# High neck blouse — internal prototype draft (SPIKE-011)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0016). Commercial-use rights **pending** (R-0015).

`high_neck_blouse.draft` encodes "High Neck Blouse" (p. 90) from *Zarapkar System of
Cutting*: the V-neck version, "cut like Saree blouse except neck proportions", so every
point other than the neck follows `zarapkar_saree_blouse` (pp. 88–89), with the ladies'
"Plain sleeve" (p. 46). Back `b*`, front `f*` and `fx` (the book's point X), sleeve `s*`/`m*`.

`inputs_book_example.json`: the saree blouse's measures ("Measures: see page 87") and
chosen parameters: centre front dart 2 cm (1.5–2), neck stand 2.5 cm (2.5–3).

Checks: the front stand edge X-18 (9.1 cm) joins the back neck 0-4 (7.5 cm); the book
makes 20-19 "back neck plus 1 to 1.5 cm". Front shoulder 11.3 cm against the back 9.6 cm.

## Interpretations for the Pattern SME to confirm (SME-0016)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Back 3-0 = 1/12 chest, 4-3 = 1.5 cm, neck 0-4 | 3 on the top line; 4 raised 1.5 cm above it; no back neck depth at 0 | — |
| 2 | Front 18-13 = 1/12 chest + 1 cm, 19-18 = 2.5 to 3 cm | 19 between 18 and 13 (as drawn); parameter `neck_stand` | — |
| 3 | Join 14-19 and produce to 20 (20-19 = 1/12 chest + 2.5 cm); X squared out from 20, X-20 = 18-19; join 18-X | front edge 14→20 straight (the V), stand top 20-X, stand side X-18 | Is X-18 sewn to the back neck 0-4? It is 1.6 cm longer here |
| 4 | 23-21 = 2 cm (saree blouse: 1.5 cm) | 2 cm; 21 kept where the saree blouse puts it (1.5 cm + back 5-0 from 13) | Shoulder 1.7 cm longer in front than at the back — ease or adjust? |
| 5 | Everything else | as the saree blouse (see its README items 2–13) | — |
