# COMPLETION_REPORT — SPIKE-002

- **Issue:** SPIKE-002 — Seam allowances (sewing line vs cutting line) and prototype correction
- **Implementer / reviewer:** Claude (Opus 5.5); self-review only (D-0002). ADR-0003 architecture review, Pattern SME review (SME-0010) outstanding.
- **Release state:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW` — prototype remains internal and production-blocked.

## Correction
SPIKE-001's fixture README called the drafted pieces "net (sewing-line)". The source says 1 cm seam allowance is included in every draft (p. 24, note 6), so the drafted outline is the **cutting** line. Draft version 2 encodes that: the stored perimeter is now the true sewing line, 1 cm inside the drafted line.

## Delivered
- CGDM: optional `seam_allowances` on pieces (full coverage, finite, ≥ 0); schema contract + valid/invalid fixtures; ADR-0003.
- Geometry: `offset_curve` (lines exact; cubics fitted and subdivided to the profile flattening deviation), `cut_line` (derived, mitre/bevel), `curve_crossing`, `polygon_self_intersects`.
- Validation: `M1.CUT_LINE.SELF_INTERSECTION`.
- Draft language: `allowance A B w included|added` (every edge once, no defaults; insets with corner trimming/extension), `mark CODE A forward|back d`; drafts whose pieces are not reviewable are refused; budgets for allowance width, corner search and segment count.
- Prototype v2: 1 cm included on seams, `hem_inturn` (5–9 cm, example 7 cm) added below the bottom line, pocket marks (3 cm and 3 cm + ⅙ seat from point 8); README interpretations 16–18; new measurements on the sewing line.
- View/web: display-list `cut_line`; canvas draws the cutting line solid and the sewing line dashed. SVG likewise; piece order follows the draft.
- DXF: additive `PCAD_CUT` layer (only when allowances exist); round trip checks it; allowance widths reported as not carried.

## CI evidence
- GitHub Actions CI run 38222593348 on b2f7b65: all 11 jobs passed (kernel on 3 OS, contracts, golden suite, web, desktop ×3); images + drill run 38222594602 passed.

## Evidence (local; Rust 1.97.0 with --ignore-rust-version — A-0007)
- `cargo test --workspace`: 246 passed, 0 failed. Clippy -D warnings, fmt: clean. Boundaries: PASS.
- `run_golden.py` (manifest, kernel.cli, kernel.adversarial 39/39, boundaries): PASSED. All pre-existing goldens (mock trouser package, DXF, display list, round-trip report) byte-identical.
- Web: 42 tests; `tsc` clean. Schema fixtures validated with jsonschema (valid 2, invalid 2 as expected).
- Fitted sewing-line curves within 0.0094 mm of the exact 1 cm offset; cutting line reproduces the drafted line.

## Not achieved
Fly, waistband, turn-ups, inlays (source ambiguous — SME). Allowance values for the platform at large (SME-0010).
