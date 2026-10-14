# Choli blouse — internal prototype draft (SPIKE-010)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0015). Commercial-use rights **pending** (R-0015).

`choli_blouse.draft` encodes "Choli Blouse" (pp. 87–88) from *Zarapkar System of
Cutting*, with the back and points 20–24 taken from the "Saree Blouse" (pp. 88–89; the
book says "page 87", an earlier edition's page number) and the ladies' "Plain sleeve"
(p. 46). Back `b0`–`b12` (fold at 2-0), front `f13`–`f28` (centre front on the left as in
the book), waist strap `w*`, sleeve `s*` shown unfolded (`m*` = mirrored front half).

`inputs_book_example.json`: the book's measures (chest 80, front length 34, shoulder 16,
sleeve with shoulder 40.5 cm), a sleeve round of 24 cm (not in the choli's list; the
ladies' value from the table on p. 45) and chosen parameters: front neck 6 cm below the
chest line (5–7.5), strap width 3.5 cm (3–4).

Checks: front side seam 16.7 cm less the 1.5 cm dart at 28 against the back 14.8 cm.
Armholes front 17.1 + back 14.7 cm against a 38.3 cm sleeve head (+6.5 cm; the book asks
for 2.5–4; see item 7).

## Interpretations for the Pattern SME to confirm (SME-0015)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Back "as given on page 87" with 2-0 = front length − 2.5 cm, 3-0 = 4 cm, 4-0 = 1/12 chest | the saree blouse back (pp. 88–89) with these changes | Is the saree blouse the page meant? |
| 2 | Front lines produced from the back | 13 on the back's chest line, 14 and 17 on its bottom line, 16 on its top line | — |
| 3 | 19-15 = 5 to 7.5 cm | parameter `neck_drop` | — |
| 4 | "Keep points 20 to 24 as given on page 87" | 21-16 = shoulder + 1 cm, 23-21 = 1.5 cm, 22 on the chest line below 21, 24 = 2.5 cm above 22 (as in the saree blouse) | — |
| 5 | Bottom 26-18 | straight line; 27 measured along it from 18 | Shape? |
| 6 | Darts 2 cm at 27, 1.5 cm at 28, 1 cm at 24 (no lengths given) | all point to a bust point above 27 and level with 28, stopping 2.5 cm short; the dart at 24 is drawn as its centre line | Dart lengths? |
| 7 | Sleeve not described for the choli | ladies' plain sleeve (p. 46) with a sleeve round measurement added | Which sleeve, and how is the large crown ease set? |
| 8 | Waist strap: width 3–4 cm, length 35 cm "or to taste"; two straps joined at 18-17 | 35 cm × `strap_width`, cut 2, 1 cm included | Should the length be a per-case choice? |
| 9 | Fronts | two fronts (left and right), back on the fold | — |
| 10 | Inlays: 2–2.5 cm outside 8-10 and 13-26; sleeve 2 cm at 10-4 | not encoded (the outline carries 1 cm included only) | Add inlays as extra width? |
| 11 | Seams | 1 cm included everywhere except the back fold; sleeve end 3 cm inturn added | Allowance on the strap? |
