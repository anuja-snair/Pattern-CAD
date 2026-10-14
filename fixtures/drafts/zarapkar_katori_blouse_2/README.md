# Katori blouse 2 — internal prototype draft (SPIKE-016)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0021). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`katori_blouse_2.draft` encodes the *drafting method* of "Katori Blouse - 2" (pp. 94–95), using the front draft of "Katori Blouse - 1" (p. 93), the back of the "Saree Blouse" (pp. 88–89) and the "Plain sleeve" (p. 46) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Katori Blouse-1 example (chest 86, waist 68, full length 29, shoulder 16.5, sleeve with shoulder 35, sleeve round 24 cm).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0021)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Figs. 1–2: cut the katora and the lower part; cut 1 cm off 1-3-1 and 2-3-2 | the katora's and the peti's sewing lines are joined (the 1 cm seam allowances are removed) | — |
| 2 | Fig. 3: cut the lower part at 3-3, place 2-3 on 1-3 and 3-2 on 3-1 | each peti half is moved rigidly so its sewing line lies on the matching side of the katora's V; points carried by their distance along and below the line | — |
| 3 | Fig. 4: join 5-6 straight; dart 2-1-3 | dart from the opened waist up to the V apex (point 1); the waist line runs straight across the dart | Is the side 5-6 straightened further? |
| 4 | Side piece, back, sleeve | as Katori blouse-1; the waist yoke is not used (plain bottom) | — |
| 5 | Side seam lengths | the centre front's side edge is 1 cm shorter than the side piece's (21.7 against 20.7 cm), from the removed seam | Ease, or shorten the side piece? |
