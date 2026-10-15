# Full open shirt — internal prototype draft (SPIKE-021)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0026). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`full_open_shirt.draft` encodes the *drafting method* of "Full Open Shirt" (p. 157) with the other proportions of the "Half Open Shirt" (pp. 154–156), plain full sleeve (p. 149) and Shakespeare collar (p. 152) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Half Open Shirt example (neck 35, chest 80, full length 76, shoulder 20, sleeve length 58 cm) with a closed-collar extension of 5 cm.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0026)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Line 0-1-2 at 7.5 cm (open collar) or 5 cm (closed collar) from the edge A-B | front extension parameter; fronts cut as a pair; centre front and the 1.25 cm stand fold marked | — |
| 2 | Other proportions as the half open shirt | see that README | — |
| 3 | 13-11 = ⅛ chest; shape 13-14 | front side ends ⅛ chest above the bottom and rounds into 14; the back is given the same so the side seams match | Should the back keep the half-open shirt's 13? |
