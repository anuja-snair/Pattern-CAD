# COMPLETION_REPORT — SPIKE-006 (pattern editor + edit chat)

- **Decision:** D-0025. **Reviewer:** self-review only (D-0002). **State:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`.

## Delivered
- Kernel: `point_edits` in draft inputs (move a named point as it is constructed; checked: known points, once each, finite, ≤ 200), `draft-describe` lists point names, `draft --display` writes the editor display list.
- Catalogue: manifest `points` (label + "let out" direction) and `length_measurement`, cross-checked against the kernel's point list.
- AI: `pattern_ai.pattern_edit` (template `pattern_edit@1`, schema, domain checks, deterministic reader) → proposals only.
- API (control plane + workstation): `point_edits` on drafting, `display` in the result, `POST …/assistant/pattern-edit` (audited without text or values on the control plane).
- Web: "Edit pattern" opens the editor — drag points (1 mm snap), let out / take in, exact moves, value changes, recorded-edit list with remove, undo, reset, zoom, live measures, downloads, and the chat with Apply.

## Evidence (local)
Rust 251 passed (clippy, fmt, boundaries clean); golden suite 11/11 PASSED (manifest refreshed for the new descriptions/manifests); API 231 passed; AI 70 passed; ruff, mypy, contracts/OpenAPI (additive) PASS; web 53 tests, tsc, build OK. Browser run against the workstation server: drag "Side hem" → recorded and re-drafted; chat "let out the side waist 1 cm and lengthen by 2 cm" → two proposals → Apply → side seam 46.3 → 48.3 cm.

## Limits
Edits move existing points only (no new points, e.g. a hip point on a straight side seam). Free drawing, saving edited patterns as revisions and a real AI model are later steps.
