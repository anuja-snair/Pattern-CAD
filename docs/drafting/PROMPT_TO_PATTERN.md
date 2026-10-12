# Prompt to pattern (SPIKE-003)

Status: `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`.

```
describe (text + optional image)
   → assistant: choose a garment draft from the catalogue, read the values the text states, ask for the rest
   → person: check / edit / complete every value and confirm
   → kernel: draft the pattern (sewing + cutting lines, marks, report)  — `pattern-kernel draft`
   → review / approve (existing revision workflow)
```

## Rules that keep it safe

- **Garments are data.** Each garment is a draft file (`*.draft`) plus a manifest
  (`garment.json`) in `fixtures/drafts/<draft_id>/`. The platform code has no
  garment knowledge. A draft is signed off by people; until the Phase 2 pack
  approval path exists every draft is `internal_prototype` and its output is
  production-blocked.
- **The AI never drafts.** It returns a draft ID from the catalogue and values it
  can *quote* from the text; anything else is rejected and re-asked. Parameter
  values outside the draft's own range are re-asked. No defaults are filled in.
- **Images never give measurements.** An image is sent to a provider only with
  tenant consent and an image-capable provider; it can add style cues only.
- **A person confirms.** The drafting endpoint requires `confirmed: true` and
  exactly the draft's measurements and parameters.
- **Privacy.** Request bodies are never logged; audit events carry identifiers
  and digests only.

## API

| Endpoint | Permission | Purpose |
|---|---|---|
| `GET /v1/garment-drafts` | `project.view` | catalogue (ranges come from the kernel's description of each draft) |
| `POST /v1/projects/{id}/assistant/garment-intake` | `body_profile.create` | text (+ image) → draft choice, unconfirmed values, questions |
| `POST /v1/projects/{id}/patterns/draft` | `generation.run` | confirmed inputs → `.pattx` (base64), report, SVG |

Server settings: `PATTERN_DRAFTS_DIR`, `PATTERN_KERNEL_CLI`, `PATTERN_AI_MODE=mock`.

## Adding a garment

1. Write `<draft_id>/<name>.draft` (see `DRAFT_LANGUAGE.md`), `inputs_book_example.json`
   and `garment.json` (labels, help text, style keywords; measurement and
   parameter codes must equal the draft's).
2. `UPDATE_GOLDEN=1 cargo test -p pattern_cli --test draft` writes
   `expected/description.json`; review and commit it. The catalogue test fails
   if the manifest and the draft disagree.
3. Add the draft's interpretation list to its README for the Pattern SME.

## Running it locally (development)

```
make api-dev   # with PATTERN_AI_MODE=mock PATTERN_KERNEL_CLI=… PATTERN_DRAFTS_DIR=fixtures/drafts PATTERN_DATABASE_URL=…
VITE_PATTERN_DEV_API=/ VITE_PATTERN_DEV_TENANT=<uuid> VITE_PATTERN_DEV_ACTOR=<uuid> pnpm --filter @pattern-cad/web dev
```

The browser demo (no server) shows the screen and replays the recorded kernel
output of each draft's book example; the assistant and live drafting need the
server.

## Not yet

- A real AI provider (and image analysis) — owner decision on provider, data
  retention and cost (R-0016); the deterministic mock is used meanwhile.
- Saving the drafted package as a project revision from this screen (the
  package can be downloaded and uploaded through the revision workflow).
- More garments: each needs a draft written and reviewed (SME).
