# COMPLETION_REPORT — SPIKE-015 (garments batch 8: frocks)

- **Trigger:** Product Owner, 2026-10-14 ("okkay add all the other garments in the material I provided").
- **Reviewer:** self-review only (D-0002). **State:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`; drafts `internal_prototype`, rights pending (R-0015), SME review SME-0020.

## Delivered
- `zarapkar_umbrella_frock` (p. 77) — back-opening bodice with button stand, full-circle skirt.
- `zarapkar_flared_frock` (p. 78) — kimono bodice opening at the front, quarter-circle skirt cut two.
- `zarapkar_frilled_frock` (p. 79) — umbrella-frock bodice, gathered skirt (frills and yoke not dimensioned in the book).
- `zarapkar_baby_frock` (pp. 80–81) — front and back yokes, gathered skirts cut up to the underarm, plain sleeve.
- `zarapkar_summer_frock` (p. 82) — sleeveless body with suspenders.
- `zarapkar_frock_petticoat` (pp. 82–83) — one-piece slip with square neck and back opening.
- `zarapkar_school_uniform` (p. 84) — sleeveless bodice with a pleated skirt.
- Manifests, book example inputs, README interpretations, kernel descriptions, byte-exact goldens and gallery sketches.

## Behaviour changes
- Where a frock's skirt joins its bodice, the skirt's waist sewing line is computed from the drafted bodice waist seam, so the join fits (umbrella 68 cm, flared 60.6 cm in the examples) — the book's waist formulas are SME questions.
- The assistant counts a keyword inside a longer matched keyword once ("girls frock with frills" → frilled frock), keeps a garment's own sleeve when it does not offer it as a part (baby frock), and does not pair a garment that has a skirt with another skirt. The composer refuses a swap onto a garment that drafts its own part. The model's allow-list now includes each draft's pieces.

## Evidence (local)
Baby frock sleeve head 26.5 cm on a 23.8 cm armhole. Kernel goldens pass; ai-orchestrator 102 passed, api 234 passed (all offered mixes draft), web 57 passed.
