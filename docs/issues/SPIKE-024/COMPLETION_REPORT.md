# COMPLETION_REPORT — SPIKE-024 (design builder: any described dress or top)

- **Trigger:** Product Owner, 2026-10-15 ("whatever the user enters … new design or old … even if the garment is not present, we draw the CAD design").
- **Reviewer:** self-review only (D-0002). **State:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`; built designs are `internal_prototype`, SME review open (see SME register, SPIKE-024). Decision D-0029.

## Delivered
- `pattern_ai.builder`: a design = kind (dress, top) + fit, neckline, collar, sleeve, cuff, closure, skirt, pockets. It writes the draft text from book blocks, with the joins computed to match: skirt waist = bodice waist with the darts closed, collar neck edge = the drafted neckline, cuffs from the sleeve round, ties/buttons spaced on the opening, zip marks on the seam.
- Intake: the model may answer with `design` (listed values only). The mock reads features from the text and builds when nothing in the catalogue fits, or when the person asks for a new design and the catalogue match is not a named garment of that kind. Keys `build:…` resolve everywhere a draft ID or mix key does (intake, drafting API, editor).
- Web: a built design shows as "(new design)" with the blocks it is built from and the checks for a pattern maker.

## Flow
Description → intake (catalogue garment, mix, or built design) → the measurement page asks for exactly what the chosen garment needs → the kernel drafts the CAD pattern → edit.

## Evidence (local)
All 6,048 feature combinations draft in the kernel (sweep); a spread of 260 is in the API test suite. Example joins: fitted dress front bodice waist 18.6 / skirt 18.7 cm; full-circle 18.5 / 18.6 cm; shirt collar 21.1 / neckline 21.1 cm. ai-orchestrator 112 passed, api 236 passed, web 57 passed.

## Limits
Fixed vocabulary (no free-form shapes); kinds dress and top; one bodice block family (choli / saree blouse) for both fits.
