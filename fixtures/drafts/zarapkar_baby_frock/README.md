# Baby frock — internal prototype draft (SPIKE-015)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0020). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`baby_frock.draft` encodes the *drafting method* of "Baby Frock" (pp. 80–81) with the "Plain sleeve" (p. 46) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: the book's example (chest 50, bodice length 10, frock length 45, shoulder 11.5, sleeve with shoulder 23, sleeve round 16.5 cm) and a 6 cm hem turning (5–10 cm).

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0020)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Four-layer fold at 1-0 and 4-0 | front and back yokes cut on the centre fold, separated along the shoulder 2-6 | — |
| 2 | 1-0 = bodice length + 1; 2-0 = ¹⁄₁₂ chest; 3-0 = ¹⁄₁₂ chest + 1; 4-0 = shoulder + 1; 6-4 = 1.5 | as written | — |
| 3 | 7-1 = 1.5; shape 7-5 (front only) | front yoke bottom curves 1.5 cm lower at the centre | — |
| 4 | Back: 8-0 = 1.5; 9-5 = 1.5; scye 6-9 | 9 is 1.5 cm outward from 5, so the back yoke is wider at the underarm | Is 9 outwards from 5, or above it? |
| 5 | Skirt fold 10-11; 11-10 = skirt length + 1.5 | skirt length = frock length − bodice length | — |
| 6 | 12-10, 13-11 = ¼ chest for gathers; 14-12 = ¼ chest + 4; 15-13 = ¼ chest + 6.5 | as written; the skirt top 10→18 is gathered onto the yoke bottom (mark at 12) | — |
| 7 | 16-15 = 1.5; 17-14 = 2.5; 18-12 = 5-1 of bodice; 19-18 = 1.5 | front skirt scye 18→17, back 19→17 with 19 1.5 cm towards the side; front and back skirts are separate pieces | — |
| 8 | Back opening | marked down the centre-back fold of the back yoke and skirt | Opening to half or full length? |
| 9 | Puffed sleeve (fashion) | the plain sleeve (p. 46) is used, with its crown depth from the yoke scye; head 26.5 cm on a 23.8 cm armhole in the example | Which puff sleeve draft should be used? |
| 10 | Tucks (fig. 5) | not encoded | — |
