# Tie-Front Choli Shirt Dress — internal prototype draft (SPIKE-023)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0028). Commercial-use rights for the method are **pending an owner
decision** (R-0015).

`tie_front_choli_shirt_dress.draft` encodes the *drafting method* of an original fusion design built on book blocks: the "Choli Blouse" and "Saree Blouse" bodice (pp. 87–89), "Puffed sleeve - 1" (p. 51) and the sleeve band (p. 50) from K. R. Zarapkar &
A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala). Point numbers follow the
book. No book text, diagrams or scans are in this repository.

`inputs_book_example.json`: no measurements were supplied with the request, so a sample body is used (chest 86, waist 70, waist length 38, shoulder 16 (half), sleeve length 15, sleeve round 30, skirt length 60 cm) with mid-range choices. Enter the wearer's own measures in the app.

`garment.json` is the catalogue entry the assistant uses to recognise the garment
and to ask for its measurements; `expected/` holds byte-exact goldens (package,
report, 1:1 preview, kernel description).

## Interpretations for the Pattern SME to confirm (SME-0028)

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | Bodice | choli front (chest/4 + 2.5) and saree-blouse back (chest/4 + 1.5), scye depth chest/8 + 5, taken down to the natural waist (waist length; front 1.5 cm longer at the centre for the bust) | Is chest/4 + 2.5 / + 1.5 the comfort wanted for a dress bodice? |
| 2 | Waist | each quarter = waist/4 + 1 cm ease + dart; bodice and skirt waists agree (front 18.6 / 18.7 cm, back 19.0 / 19.2 cm in the example) | — |
| 3 | Darts | 2 cm waist darts front and back; 1.5 cm side bust dart; dart tips 2.5 cm short of the bust point (choli rule) | Add the choli's 1 cm armhole dart? |
| 4 | Neckline | shirt-collar neck: front depth parameter (7–10 cm), back neck 2 cm | — |
| 5 | Front closure | edge to edge at the centre front, 4 cm cut-on facing folded on the centre-front line; two pairs of ties stitched at ⅓ and ⅔ of the opening (stitching guides marked) | Should the ties be set into the facing fold or topstitched? |
| 6 | Collar | shirt collar in two pieces (fall and stand), centre back on the fold; stand neck edge = half the drafted neckline (20.8 / 20.7 cm), front end rises 1.25 cm | — |
| 7 | Sleeves | Puffed sleeve - 1: crown raised 3.75 cm for gathers, length + 1 + fullness; sleeve head 47.6 cm on a 38.8 cm armhole (8.8 cm gathered between the gather notches) | Gather amount? |
| 8 | Cuff | sleeve band: sleeve round + 3 cm long, folded lengthwise to the cuff width; sleeve bottom 32 cm eased into 31 cm | — |
| 9 | Skirt | A-line front panel on the fold and back panels as a pair; waist = waist/4 + 1; flare parameter added at each side hem; side seam made equal to the centre length and the hem curved to meet it | Is the flare even enough, or should it be split by a slash-and-spread? |
| 10 | Zipper | concealed zipper in the centre-back seam (1.5 cm allowance): from 15 cm above to 20 cm below the waist | Zip length? |
| 11 | Pockets | optional side-seam pocket bags (cut 4), opening 3–19 cm below the waist marked on both skirt side seams | — |
| 12 | Waist seam facing | 5 cm strips, front pair and back pair, laid inside over the waist join | — |
| 13 | Seams and hems | 1 cm included everywhere, 3 cm hem added on the skirt | — |
