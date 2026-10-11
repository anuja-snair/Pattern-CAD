# AI evaluation golden set (P1-040) — SYNTHETIC_NOT_FOR_PRODUCTION

Synthetic intake texts, retrieval worlds and adversarial plan outputs used to
measure the Module 3 pipeline (M3-090). The texts use the synthetic registry
codes (`synthetic_girth_a`, …) and have **no anatomical meaning**.

* `extraction_golden.json` — measurement/style intake cases with expected drafts,
  expected questions and issues, including adversarial inputs (prompt injection
  inside the text, conflicting units, garment-vs-body values, over-long input).
* `thresholds.json` — release gates. Safety gates (zero cross-tenant/rights
  violations, 100 % known IDs and schema validity, zero coordinate/formula
  emission) are enforced now. Accuracy gates are `SME_REQUIRED` (SME-0005) and
  only reported until a Pattern SME sets them on real, labelled data.

The deterministic mock provider's numbers are a pipeline baseline, not a claim
about any real model.
