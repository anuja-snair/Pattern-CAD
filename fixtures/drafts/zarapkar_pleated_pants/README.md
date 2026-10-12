# Pleated pants — internal prototype draft (SPIKE-001)

**Status:** `internal_prototype` — NOT FOR PRODUCTION OR CUTTING. Not reviewed by a
Pattern SME (SME-0009). Commercial-use rights for the method are **pending an owner
decision** (R-0015). Every output carries the production-blocking restriction label.

## What this is

`pleated_pants.draft` encodes the *drafting method* for "Pleated Pants" from
K. R. Zarapkar & A. K. Zarapkar, *Zarapkar System of Cutting* (Navneet/Gala),
pp. 125–126, as data for the garment-neutral `pattern_draft` runtime. Point
numbers follow the book (`p0` = point 0). No text, diagrams or scans from the
book are in this repository — only the construction steps re-expressed in the
draft language.

`inputs_book_example.json` holds the book's own worked-example measurements
(full length 104, inside leg 73, waist 76, seat 92, bottom 43, belt width 4 cm),
not a real person.

`expected/` holds byte-exact goldens: the `.pattx` package, the geometry report
and a 1:1 SVG preview (prints true to size at 100 %; check the 100 mm bar).

```
pattern-kernel draft pleated_pants.draft inputs_book_example.json \
  --out pleated_pants.pattx --report report.json --svg preview.svg
pattern-kernel dxf-export pleated_pants.pattx --out pleated_pants.dxf
```

## Interpretations for the Pattern SME to confirm (SME-0009)

Each is a reading of the text or diagram, not a tailoring decision made by software.

| # | Step | How it is encoded | Question |
|---|---|---|---|
| 1 | 1–0 "full length, less belt-width plus 1 cm" | (full length − belt width) + 1 cm | Or full length − (belt width + 1 cm)? |
| 2 | 8–5 = ¼ waist + 7.5 cm | from 5 along the top line towards 0 | — |
| 3 | 11–4 on "a line midway across the angle 10-4-9" | on the angle bisector at 4 | — |
| 4 | 13, 14 "square down from 12" | crease line to the knee (3) and bottom (1) lines | — |
| 5 | "Join 19-17 and shape 9-15" | 15 = line 19–17 meets the knee line; curve 9→15, then straight 15→17 | — |
| 6 | 16–13 = 15–13 | mirrored across the crease | — |
| 7 | 21–5 = 1 cm, "shape 20-21" | 21 is 1 cm below 5; waist curve leaves 20 horizontally | — |
| 8 | "Suppress 2.5 cm in the pleat at 23" | 23a/23b at ±1.25 cm, centred on 23 | Centred, or measured from 23 in one direction? |
| 9 | 30–10 = 2.5 cm "for seat angle" | 30 is 2.5 cm **above** 10 on the centre-front line (from the diagram and the erect/stooping note) | Confirm direction; posture adjustment rule? |
| 10 | "Join 19-30 and produce to 31-32" | 31 = that line meets the top line; 32 continues beyond 31 | — |
| 11 | 33–27 = 1 cm, "shape 27-28" | 33 is 1 cm below 27; back inseam runs 33→28 | Does the inseam start at 33 or 27? |
| 12 | 34–32 = ¼ waist + 4 cm | 34 on the top line at that distance from 32 | — |
| 13 | 35–34, "36 squared down from 35" | 35 along the waist line from 34; 36 perpendicular to the waist line, 9 cm | Dart width is not given (drawn as a centre line) |
| 14 | "Draw side-seam 34-16-18" | curve 16→34 leaving 16 along 18→16; straight 16→18 | The diagram suggests the back hip may follow the 0–1 line near 2 — confirm the curve |
| 15 | "shape" curves generally | cubic Béziers through the named points; interior tangents from neighbouring points, end tangents from the adjoining straight lines (A-0009) | Accept against a 1:1 paper draft? |

Parameter choices in `inputs_book_example.json`: the book gives ranges for 27–9
(5–6.5 cm) and 32–31 (2.5–4 cm, flat to prominent seat). The example uses the
mid-points (5.75 cm and 3.25 cm) only so the prototype can run; they are not a
recommendation. The draft has no defaults — every run must choose them.

## Not encoded (yet)

Pocket position/opening (3 cm below 8, opening ⅙ seat), fly (p. 124), waistband
(p. 117), turn-ups (24–26) and back turn-up allowance, point 37, hem inturns
(5–9 cm), seam allowances, knee notches and any notch other than the pleat marks.
The draft produces net (sewing-line) pieces only.

## Result with the book example (from `expected/report.json`)

| Measure | Front (mm) | Back (mm) |
|---|---:|---:|
| Inseam (fork point → hem) | 742.9 | 739.7 |
| Side seam (hem → waist) | 1012.6 | 1011.5 |
| Rise (waist → fork point) | 283.4 | 368.8 |
| Waist line (incl. pleats / to dart) | 265.6 | 230.0 |

Front and back inseams differ by 3.2 mm and side seams by 1.1 mm. These are
reported for review; acceptance limits are SME_REQUIRED (SME-0007).
