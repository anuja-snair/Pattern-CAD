# ISSUE_PACKET — P1-010

1. **Objective** — CI foundation and contract gates, plus the bootstrap/preflight developer commands. Phase 1 / Sprint 1 / M5. Risk: Medium.
2. **Controlling requirements** — Phase 1 "Pull-request CI" items 1–8; FND-020 (`make bootstrap/dev/desktop-dev/test/preflight/golden/private-up/private-down`); FND-070 (Phase 0 schemas copied to `contracts/json-schema/` at bootstrap); FND-080/120 (schema/OpenAPI/event checks, generated-contract drift); Phase 1 "Mandatory initial sequence" step 5 (`make bootstrap`, `make contracts`, `make test`, `make compose-check`).
3. **Dependencies** — P1-003, P1-005, P1-006, P1-008 (all complete).
4. **Allowed paths** — `.github/workflows/ci.yml`, `Makefile`, `tools/bootstrap/**`, `tools/conformance/validate_contracts.py`, `contracts/**`, `fixtures/contracts/**`, `crates/domain/src/tolerance.rs` (fixture test), `pyproject.toml`/`uv.lock` (jsonschema), `.gitignore`, docs/registers.
5. **Forbidden** — release.yml, Docker Compose, SBOM/licence scanning (P1-054/055).
6. **Contracts** — 7 Phase 0 boundary schemas copied byte-identical; new `tolerance-profile.schema.json`, `events/event-envelope.schema.json`.
7. **Fixtures** — `fixtures/contracts/<schema>/{valid,invalid}/` (tolerance profile ×3, event envelope ×2, generation plan with coordinates ×1).
8. **Approach** — Contract validator (Draft 2020-12 meta-validation, unique `$id`, fixture expectations with format checks, OpenAPI regenerate-and-compare); Rust test binds `ToleranceProfile` to its JSON fixture; bootstrap script checks arch/pins/native deps/ports/fixtures and installs frozen locks; CI jobs: rust-kernel (3 OS), desktop (3 OS), web, python+contracts, db (pgvector 0.8.2-pg18 service), secret scan.
9. **Tests** — Fixture expectations; boundary negative tests; all suites via `make preflight`.
10. **Commands** — `make doctor`, `make preflight`, YAML parse of `ci.yml`.
11. **Security/privacy** — Event envelope schema forbids measurement/image/geometry keys in payloads; CI DB password is a throwaway service credential; `permissions: contents: read`.
12. **Migration** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None. Pack's P1-003 bootstrap scope (not delivered by the earlier P1-003 commit) is delivered here (D-0010).
15. **Evidence** — COMPLETION_REPORT.md.
