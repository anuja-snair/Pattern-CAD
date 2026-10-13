# COMPLETION_REPORT — SPIKE-009 (garments batch 3: shirts & kurtas)

- **Trigger:** Product Owner, 2026-10-13 (batch 3 of the four chosen garment groups).
- **Reviewer:** self-review only (D-0002). **State:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`; drafts `internal_prototype`, rights pending (R-0015), SME review SME-0014.

## Delivered
Drafts with manifests (keywords, measurement help, editor point labels, length measurement), book example inputs, README interpretation tables, kernel descriptions and byte-exact goldens:
- `zarapkar_nehru_shirt` — front, back, full sleeve (unfolded), stand collar, pocket lining, chest pocket.
- `zarapkar_kalidar_kurta` — centre part (front and back halves joined at the shoulder fold), sleeve, kali ×4, bagal ×2.
- `zarapkar_half_open_shirt` — front with fold edge, back, yoke, sleeve, collar fall and stand (no allowances added; narrow ends), pocket.

## Evidence (local)
Nehru shirt neck seam 38.2 cm for a 38 cm neck, sleeve head 3 cm over the armhole. Kurta kali side 66.7 cm against the centre part 66.3 cm. Half open shirt side seams equal (38.4 cm); yoke edge 13.6 cm against the front shoulder 13.3 cm. The assistant picks each garment from a description ("nehru shirt", "kalidar kurta", "men's shirt", "kurta") and asks for neck and the other measurements; "stand collar shirt" is ambiguous and asks which garment. Kernel goldens for all twelve garments pass; golden suite 11/11; API 231, AI 71 passed; clippy and fmt clean.
