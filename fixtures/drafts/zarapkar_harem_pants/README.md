# Harem pants — internal prototype draft (SPIKE-020)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0025). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`harem_pants.draft` encodes the *drafting method* of "Harem Pants" (p. 142), drafted as the "Ladies Flared Pants" (pp. 140–141) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Ladies' Pants measures with the book's 81 cm bottom.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0025)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | As the flared pants, adding about 5 cm to the full length | 5 cm added to both the full length and the inside leg (the fork stays) | Add the 5 cm below the fork only? |
| 2 | Placket about 10 cm at the bottom; cuff with a 2.5 cm overlap | placket marked on the side seam; cuff not drafted (size not given) | Cuff width and length? |
| 3 | Fashion 2 (pyjama top with casing) | not encoded | — |
