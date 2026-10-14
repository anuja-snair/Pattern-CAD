# Raglan blouse — internal prototype draft (SPIKE-016)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0021). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`raglan_blouse.draft` encodes the *drafting method* of "Raglan Blouse" (pp. 91–92) on the bodice of the "Plain Blouse" (p. 86) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the Saree Blouse measures of p. 87 (chest 87, full length 33, shoulder 16.5, sleeve round 24 cm) with the raglan sleeve with shoulder 35.5 cm.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0021)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Bodice: as the Plain Blouse (p. 86) | front with V neck, waist and side darts; back with waist dart; the plain blouse's centre dart is left out | Keep the centre dart? |
| 2 | Join 7-0 | the line from the underarm (plain blouse point 9) to the neck point 0; the book's raglan 7 is read as the underarm | Is the raglan 7 the underarm point? |
| 3 | 8 and 18 (fig. 3) | where that line meets the front neck (V) and the back neck (chord) | Are 8 and 18 these crossings? |
| 4 | 9-6 = 2 cm; 19-9 = 1.5 cm | 9 on the scye bisector 2 cm from 6; 19 1.5 cm nearer the corner (0.5 cm), so the back keeps more cloth | Is 19 towards the corner or away from it? |
| 5 | Sleeve fold 2-5-0; 2-0 = sleeve with shoulder + 1.5 | sleeve drafted on the bodice's 0, 1, 3, 4, 5, 8, 18 and unfolded (back half mirrored) | — |
| 6 | 12, 13-12 = 2.5 (front), 14-13 = 1.5 (back) | 12 at the bodice's 9; 13 and 14 further along the same bisector; sleeve raglan seams 8→13→7 and 18→14→7 | The sleeve seams come out 2.4 cm longer than the bodice's — ease? |
| 7 | 15-2 = ½ sleeve round + 1.5; 7-15; 2 cm inlays | underarm 7→15 with 2 cm added; 3 cm hem added at the cuff (not given) | Cuff turning? |
| 8 | Wedge dart at 3-5, 1 cm | dart on the fold from the neck point 3 to 5 | — |
| 9 | Sleeve neck edge | front neck 8→3 and back neck 3→18 (straight); notch at 3 | — |
