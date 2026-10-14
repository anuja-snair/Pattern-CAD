# COMPLETION_REPORT — SPIKE-013 (describe any garment; mixed varieties and outfits)

- **Trigger:** Product Owner, 2026-10-14: the start page takes a description of any garment; known garments open directly; new varieties or combinations are made by mixing existing patterns; the describe box's example matches the product.
- **Reviewer:** self-review only (D-0002). **State:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`; composites are internal prototypes; SME-0018. Decision D-0028.

## Delivered
- **Composer** (`pattern_ai.compose`): canonical mix keys; part swaps (sleeve, collar) and outfits (up to three garments); dependency closure and position-aware renaming of donor statements; shared body measurements across an outfit; display names, "mixed from", joins to check, example values and point labels for the composite.
- **Catalogue data:** each garment.json may offer parts (style, label, pieces, keywords) — plain sleeve (7 garments), full sleeve (Nehru shirt, men's shirt), kurta sleeve, stand collar, shirt collar. Outfit names that were keywords of one garment ("salwar kameez", "lehenga choli") were removed so they become outfits.
- **Assistant:** template `garment_intake@2` with an optional composition; domain checks accept only catalogue drafts and offered parts and re-build the composite; values map to the composite's codes. The deterministic stand-in reads named parts first, then garments best-first, crossing out the words each one used.
- **API:** drafting and chat edits accept mix keys (re-validated); drafted mixes report sleeve-head/armhole and collar/neckline differences (`fit_notes`); garment descriptions carry the book example, `mixed_from` and `checks`.
- **Web:** the start page is a single description box; the pattern screen offers the mixed garment, shows what it is made of and the joins to check, the garment sketches, fit notes after drafting, an example prompt and "fill with the example values" for every garment.

## Evidence (local)
All 199 offered part swaps and top + bottom outfits draft with the kernel (test_compose_kernel; the knicker as a bottom is excluded because the base garment's example seat with the knicker's 28 cm length is not a real body). "salwar kameez", "punjabi suit", "kurta pyjama", "lehenga choli", "kurta with nehru collar", "a-line frock with sleeves", "saree blouse with full sleeves" become mixes; "chudidar pyjama", "a-line frock", "nehru shirt with stand collar", "half pants" stay catalogue garments. Golden suite 11/11.
