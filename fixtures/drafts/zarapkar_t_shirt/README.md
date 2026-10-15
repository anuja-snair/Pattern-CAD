# T-shirt — internal prototype draft (SPIKE-021)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0026). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`t_shirt.draft` encodes the *drafting method* of "T-Shirt" (p. 163) with the plain full sleeve (p. 149) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 72, full length 50, shoulder 17, sleeve with shoulder 38 cm).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0026)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Front fold 0-2: 1-0 = ¼ chest; 2-0 = full length + 1; 3-0 = ¹⁄₁₂ chest; 4-3 = 2.5; 5-0 = 3-0 | front neck 5→4→3 | — |
| 2 | 6-0 = shoulder + 1; 8-6 = 2.5; 9-7 = 2.5; 10-1 = ¼ chest + 4; 12-11 = 2.5 | as written | — |
| 3 | Opening 13-14 at 0.75 from 5-1-2, ¼ chest + 2.5 long; upper layer cut, right side wider | opening line marked on the folded front | Draft the two front halves separately? |
| 4 | Back: 15-0 = 0.75; 16-3 = 3; join 16-6; scye 6-17-10 | back shoulder 16→6; 17 2 cm from the corner | — |
| 5 | 18-12 = 10, slit; 4 cm inturns | slit mark on the side; 4 cm hem added | — |
| 6 | Sleeve p. 149; collar p. 152 | p. 149 sleeve from sleeve with shoulder; collar not drafted (no neck measure). Sleeve head 36.4 cm for a 42.9 cm armhole | Which sleeve proportions suit the T-shirt's armhole? |
