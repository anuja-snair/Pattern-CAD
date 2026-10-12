# Release Evidence Register

Records gate evidence for each phase and sprint. Per MOI §11, evidence states
range from SPECIFIED through PRODUCTION_READY. AI models may advance work only
as far as AI_IMPLEMENTED_PENDING_HUMAN_REVIEW.

| Phase | Sprint | Gate | Evidence Type | Command | Result | Human Approval | Status |
|---|---|---|---|---|---|---|---|
| Phase 1 | Sprint 1 | Reproducible foundation | Local command execution (cloud container) | make preflight; pytest tests/db (PG16) | Passed with toolchain deviations A-0007/A-0008; GitHub CI not yet executed (A-0006) | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 2 | CGDM and .pattx | Local command execution (cloud container) | cargo test (domain 37, geometry 20, validation 5, commands 21, pattx 19, workspace 8); 10k replay golden; pattx golden digest | Passed; cross-platform goldens pending CI (A-0006) | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 3 | Deterministic mock generation | Local command execution + committed byte-exact fixtures | cargo test -p pattern_mtm/recipes/alterations/generation; validate_contracts.py | Passed; generated package SHA-256 9958570d…a49d reproducible | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 1 | Reproducible foundation (CI) | GitHub Actions run 38137125335 | Linux+macOS kernel, PostgreSQL 18 + pgvector 0.8.2 two-tenant RLS, web, python, contracts, secret scan | Passed except Windows kernel tests (fix pushed in 8693c60) | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprints 1–3 | Cross-platform CI | GitHub Actions run 38138844436 (commit f805d6e) | All 10 jobs: kernel + 10k-op replay golden on Linux/Windows/macOS, desktop shell on 3 OS, PostgreSQL 18 RLS, web, python, contracts, secret scan | Passed — cross-platform byte-identical goldens confirmed | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 4 | SaaS, retrieval and AI plan | Local command execution (cloud container, PG 16) + CI | pytest services/api services/ai-orchestrator tests/db; cargo test -p pattern_cli; AI eval report (enforced gates) | Passed locally: OIDC/authz negative tests, approval workflow, kernel-verified uploads, sync/branches, two-tenant retrieval with zero violations, plans with 100% known IDs and zero coordinate/formula emission, Module 2 acceptance 1.0 on synthetic set. Accuracy gates SME_REQUIRED (SME-0005) | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 5 | Operator workflow and pilot DXF | GitHub Actions run 38158548557 (commit 2c0f063) | All 10 jobs: kernel (3 OS) incl. pattern_view/editor/interchange/cli, desktop shell with editor and DXF IPC (3 OS), web (38 tests), Python + contracts, PostgreSQL 18 API integration incl. assistant endpoints with kernel plan check, secret scan | Passed. Viewport + move tool verified at 100/400/1600 % (Rust editor test); plan/approval screens show evidence and synthetic warning; DXF inspector requires explicit units and emits loss + round-trip reports. Vendor DXF compatibility not claimed (R-0011, SME-0006) | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 6 | CI + full golden suite | GitHub Actions run 38166968635 (commit 43ad861) | All 11 jobs incl. new 'Phase 1 golden + adversarial suite (make golden)': 11/11 suites, 29/29 adversarial cases; PostgreSQL 18 + pgvector API integration with production release gate, audit trail and offline sync; desktop shell on 3 OS | Passed. Artifact phase1-golden-report sha256:c84a901d…d28d4; ai-eval-report sha256:895555c2…1671 | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 6 | Multi-arch images + private-edition drill | GitHub Actions run 38166968659 (commit 43ad861) | api/web × linux/amd64+arm64 with SBOM and max provenance (OCI archives); drill: install → seed via API → backup → uninstall --delete-data → reinstall → restore → verify byte-identical through API → backup-first upgrade → verify → uninstall keeps volumes | Passed. Image archives: api-amd64 sha256:50fffc8d…79b4, api-arm64 sha256:3b1900f6…0f66, web sha256:2530bf71…6b0f / sha256:7e5d4d89…d9cf (artifact digests). SaaS drill not run (R-0012) | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 6 | Desktop pilot installers | GitHub Actions run 38164551438 (commit c9463d6) | Windows x64 NSIS: NotSigned verified, silent install, --self-check, uninstall; macOS universal app+dmg: ad-hoc, Gatekeeper rejection asserted, DMG mount, lipo universal, --self-check | Passed in UNSIGNED mode only. UNSIGNED-desktop-windows-x64 sha256:3cc6e544…f0f0; UNSIGNED-desktop-macos-universal sha256:cede5494…c1cb. Signed/notarised criterion NOT met (R-0013) | None | Failed (signing material absent) |
| Phase 2 (spike) | SPIKE-001 | Drafting runtime + pleated-pants internal prototype | GitHub Actions run 38204999985 (commit 17c5551) + images/drill run 38204999969 | All CI jobs incl. Rust kernel on Linux/Windows/macOS (draft language tests, byte-exact prototype .pattx/report/SVG goldens, robustness sweep, DXF round trip), golden + adversarial suite (37/37), web (prototype project test), desktop shell 3 OS | Passed — prototype outputs byte-identical across the three platforms. Pattern accuracy NOT assessed (SME-0009); rights pending (R-0015) | PENDING | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 2 (spike) | SPIKE-002 | Seam allowances (ADR-0003) + prototype v2 | GitHub Actions run 38222593348 (commit b2f7b65) + images/drill run 38222594602 | All 11 CI jobs incl. Rust kernel ubuntu/windows/macos (offset/cut-line tests, prototype goldens incl. PCAD_CUT round trip), contracts (new schema fixtures), golden + adversarial suite (39/39), web (cut-line canvas test), desktop shell 3 OS; images + private-edition drill | Passed — prototype outputs byte-identical across platforms; all pre-existing goldens unchanged. Allowance reading NOT assessed (SME-0010); ADR-0003 pending architecture review | PENDING | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |


## Schema

| Column | Description |
|---|---|
| Phase | Phase number |
| Sprint | Sprint number |
| Gate | Gate description |
| Evidence Type | Command / Test / Checksum / Workflow Recording / Human Approval |
| Command | Exact command executed |
| Result | Exact result output |
| Human Approval | Name and date of human approval (or PENDING) |
| Status | Passed / Failed / Skipped / Pending |