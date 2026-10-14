# Punjabi kameez — internal prototype draft (SPIKE-008)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0013). Commercial-use rights **pending** (R-0015).

`punjabi_kameez.draft` encodes "Punjabi Kameez" (pp. 95–97) from *Zarapkar System of
Cutting*. Front points are `f*`, back points `k*` (both numbered 0–18 in the book).
Version 2 (SPIKE-010) adds the ladies' "Plain sleeve" (p. 46) for the book's "sleeve as
to taste (half or full)": sleeve `s*` shown unfolded (`m*` = mirrored front half).

`inputs_book_example.json`: the book's measures (chest 80, seat 86, full length 92, waist
length 36, shoulder 16.5 cm; the book's waist 63 cm is not used by the draft), a half
sleeve of 20 cm with a 24 cm sleeve round (the ladies' values from the table on p. 45) and chosen
parameters: 4 cm hem turn-up (4–5), 3 cm back neck depth (2.5–4), opening end 7.5 cm
below the waist (7.5–10).

Checks: with the 2 cm bust dart closed, the front side seam (75.1 cm) equals the back
(75.1 cm) — the front is drafted 2 cm longer for exactly this. Armholes front 17.6 + back
16.6 cm against a 38.2 cm sleeve head: +4.0 cm, within the 2.5–4 cm the book asks for
(p. 45).

## Interpretations for the Pattern SME to confirm (SME-0013)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Front 2-0 = waist length + 2 cm, 4-0 = full length + 2 cm | front lines 2 cm lower than the back | — |
| 2 | 5-0 = 1/12 chest + 1 cm, 6-0 = 1/8 chest, both "or to taste" | fixed at the book values | Should neck width/depth be per-case choices (with what ranges)? |
| 3 | 7-0 = shoulder + 1 cm, 9-7 = 2.5 cm, join 5-9 | as written | — |
| 4 | Front 10-8 = "nearly 2.5 cm" | 2.5 cm on the bisector of the corner at 8 | Bisector, or square from 8? |
| 5 | Back 10: "except 10, … same like front" | back armhole drawn from 9 (leaving square to the shoulder-depth line) to 11 without a guide point | What is the back 10-8? |
| 6 | Bust dart at 17: 17-11 = 1/8 chest + 1.5 cm, 2 cm wide, "in the direction of bust" | 17 measured along the straight line 11→13; dart drawn to the top of the waist dart (no length is given) | Dart length / end point? |
| 7 | Waist darts at 16: 2 cm wide, 1/6 chest long "on both the sides" | diamond dart, 1/6 chest up and 1/6 chest down from the waist line | — |
| 8 | Seam allowance (p. 24 note 6) | 1 cm included on neck, shoulder, armhole and side; none on the fold | Included at the neck too? |
| 9 | Inturns 4–5 cm at 4-15 | hem turn-up added below the hem (parameter) | — |
| 10 | Side opening at 15-14; back opening 6 to 18 | notch at 14; mark on the centre back at 18 (7.5–10 cm below the waist line) | — |
| 11 | Sleeves "as to taste (half or full)" | ladies' plain sleeve (p. 46): 2-0 = sleeve length + 1 cm, 10-2 = half sleeve round + 1.5 cm, 3 cm inturn added; sleeve length and sleeve round are measurements (version 2) | Should a full sleeve use a different draft (cuff, elbow shaping)? Inlays (2 cm at 10-4) are not encoded |
| 12 | Shoulder seams | sewing-line back shoulder is ~1 cm longer than the front (neck curves differ) | Intended ease, or adjust? |
| 13 | Chest above 80 cm: slit in the left side seam at the waist | not encoded | — |
