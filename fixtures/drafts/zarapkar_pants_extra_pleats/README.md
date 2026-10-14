# Pants with additional pleats — internal prototype draft (SPIKE-020)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0025). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`pants_extra_pleats.draft` encodes the *drafting method* of "Pants With Additional Pleats" (p. 127, fig. 1) on the "Pleated Pants" (pp. 125–126) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Pleated Pants example and a 4 cm extra pleat (the book gives no amount).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0025)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Fig. 1: cut the front on the crease 1-2 (20-14) and open it at 1 | the side half (8, 23a, 23b, 22, 20, 7, 16, 18) is turned rigidly about the crease bottom 14 so the waist opens by the extra pleat; points carried by their distance along and across the crease | — |
| 2 | One or two extra pleats at 1-3 | the opening is one extra pleat between 20 and the turned 20; notches at both edges | How much, and one or two pleats? |
| 3 | Figs. 2 and 3 (opening on 4-5 to the knee, slanting pleat) | not encoded | — |
| 4 | Back | unchanged from the Pleated Pants; the front side seam is 0.1 cm off the back's after the turn | — |
