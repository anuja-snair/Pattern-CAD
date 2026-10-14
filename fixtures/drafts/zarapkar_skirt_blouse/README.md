# Skirt blouse — internal prototype draft (SPIKE-016)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0021). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`skirt_blouse.draft` encodes the *drafting method* of "Skirt Blouse" (p. 85) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 76, waist length 33, full length 43, sleeve (shoulder) 25 cm); the book's waist (61 cm) is not used by the draft.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0021)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Back fold 3-1-0: 1-0 = ⅛ chest + 7.5; 2-0 = waist length; 3-0 = full length + 1 | as written | — |
| 2 | 4-0 = ¹⁄₁₂ chest; 5-0 = 2; 6-0 = ¼ chest + 4; 7-8-9 squared down from 6; 10-6 = 2 | as written; back neck 5→4 | — |
| 3 | Join 4-10, produce to 11; 11-0 = sleeve + 1 | 11 on line 4-10 at the horizontal distance sleeve + 1 from 0 | Horizontal, or along the shoulder line? |
| 4 | Join 11-7; 12-8 = 2; side seam 7-12-9 | sleeve underarm 11→7; side seam curve through 12 | — |
| 5 | 13-2 = ¹⁄₁₂ chest + 1.5, 1.5 cm dart, front and back | fish dart at the waist, 9 cm up and 7 cm down | Dart lengths are not given. |
| 6 | Front: 14-0 = ¹⁄₁₂ chest + 1; 15-3 = 2; bottom 15-9; 16-14 = 17-15 = 2 cm stand | front cut as a pair with a 2 cm button stand | — |
| 7 | Cuff attached at the scye; Peter pan or convertible collar (p. 66) | not encoded (no dimensions on p. 85) | Give the cuff size. |
| 8 | Seams and hem | 1 cm included; 2 cm hem added (not given) | Hem turning? |
