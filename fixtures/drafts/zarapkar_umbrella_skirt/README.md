# Umbrella (circular) skirt — internal prototype draft (SPIKE-007)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0012). Commercial-use rights **pending** (R-0015).

`umbrella_skirt.draft` encodes "Umbrella Skirt" (pp. 40–41) and "Waistbelt on single
piece" (p. 34) from *Zarapkar System of Cutting*. The piece is the one-eighth wedge
drafted on the eight-layer fold (5-0-3); cut through eight layers it opens into a full
circle (fig. 1). Arcs are drawn through points every 11.25° (`i*` waist, `o*` hem); the
fitted curves match a true circle well within the profile's flattening deviation.

`inputs_book_example.json`: the book's measures (waist 60, full length 40, belt width
4 cm) and a 4.5 cm belt overlap.

## Interpretations for the Pattern SME to confirm (SME-0012)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1-0 = ⅙ waist less 0.75 cm | waist radius r | — |
| 2 | 3-1 = full length less beltwidth plus 1 cm | as the other skirts | — |
| 3 | Seam allowance at the waist | 1 cm included (p. 24 note 6): the sewn waist is then 2π(r + 1) = **64.4 cm for a 60 cm waist**; without it the cut edge is 58.1 cm | Is the 1 cm included at a circular waist, and how is the difference eased into the belt? |
| 4 | "Keep about 2 cm below 3-4 for inside turning" | 2 cm hem inturn added | — |
| 5 | Eight-layer fold | one wedge, quantity 1, edges 0-3 and 0-5 are folds (no allowance) | Should the pattern be represented as the full circle for cutting plans? |
| 6 | Side opening "slash from the waist on grain line" | not encoded (no position or length given) | Length of the slash? |
| 7 | Joins (figs. 2–5) for narrow cloth | not encoded; only the one-piece cut | — |
