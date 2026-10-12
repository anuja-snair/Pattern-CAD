# ISSUE_PACKET — SPIKE-003

1. **Objective** — Deliver the product's headline flow: a person describes a garment (text, optional image) → the assistant chooses a garment draft and reads the stated values → the person confirms → the kernel drafts the pattern. Prove garment neutrality with a second garment. Risk: High (AI-facing endpoint, sensitive data, geometry generation).
2. **Controlling requirements** — Product Owner instruction 2026-10-12; Phase 2 v2 §02 (garment knowledge in packs), §05 (AI may draft StyleSpec, ask clarifications, rank packs; never coordinates/values/formulas; images suggest style only, consent required); M3/M4 gateway, redaction, audit rules; MOI §4.5.
3. **Dependencies** — SPIKE-001, SPIKE-002; P1-036 gateway; P1-031/032 auth/authz; P1-052 audit.
4. **Allowed paths** — `crates/draft` (dart width, describe), `crates/cli` (`draft-describe`, tests), `fixtures/drafts/**`, `services/ai-orchestrator/src/pattern_ai/{garment_intake.py,mock_handlers.py}` + tests, `services/api/src/pattern_api/{routers/garments.py,app.py,settings.py,audit.py}` + tests, `contracts/openapi/openapi.json`, `apps/web/src/**` (Describe screen, types, client, demo, dev API mode, styles), `apps/web/vite.config.ts`, docs, registers.
5. **Forbidden changes** — No garment vocabulary or values in platform code; no AI-produced value reaches the kernel without person confirmation; no measurement from images; no change to the authorization matrix; no production status for draft output.
6. **Contracts and schemas** — `garment-draft-manifest/0.1` (fixtures), `pattern-draft-description/0.1` (kernel), model-facing `pattern-ai/garment-intake/1`, three new OpenAPI operations (additive).
7. **Fixtures** — Four gore skirt draft + manifest + example + goldens; pleated pants manifest; description goldens.
8. **Implementation approach** — Catalogue = manifests cross-checked against `draft-describe` (codes equal; ranges from the draft). Intake on the existing gateway with a domain check (catalogue IDs, chosen draft's codes, values quoted from the text) and deterministic post-processing (units, ranges, contradictions, questions). Image only with consent and an image-capable provider. Drafting endpoint validates confirmed inputs and runs `pattern-kernel draft` with a timeout; audit with identifiers/digests only. Web Describe screen; demo replays recorded kernel examples; development-only API mode via Vite proxy.
9. **Tests** — see COMPLETION_REPORT.
10. **Commands that must pass** — cargo test/clippy/fmt, boundaries, golden suite, `pytest services/ai-orchestrator/tests`, `pytest services/api/tests` (PostgreSQL), ruff, mypy, contracts/OpenAPI drift, web typecheck + tests.
11. **Security/privacy impact** — New endpoint accepting text and images (≤ 5 MB, JPEG/PNG/WebP, base64-validated; separate 8 MB body cap); bodies not logged; AI calls audited with data classes; images never sent without consent and a vision provider.
12. **Migration impact** — None.
13. **Rollback** — Revert the commit.
14. **Stop conditions** — STOP before customer use: real AI provider choice and evaluation (R-0016), draft reviews (SME-0009/0010/0011), rights (R-0015), identity provider for the web UI (R-0009).
15. **Required completion evidence** — COMPLETION_REPORT.md; CI run; registers D-0022, R-0016, SME-0011, human-review debt row.
