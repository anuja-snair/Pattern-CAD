# ISSUE_PACKET — P1-059

1. **Objective** — One command (`make golden`) that runs every Phase 1 golden and adversarial check, records exact commands, durations and outcomes in `golden-report.json`, and fails on any failure or skipped suite; plus a deterministic hostile-input corpus for the kernel and a reviewed digest manifest of all golden fixtures. Phase 1 / Sprint 6 / M5. Risk: Medium.
2. **Controlling requirements** — Sprint 6 exit 'Multi-architecture images, SBOM/provenance and full golden suite pass'; Gate evidence rule (commands, test reports, checksums — not screenshots or prose); M1-110 replay golden; FND-060 input safety; Phase 1 PR-CI items.
3. **Dependencies** — P1-040, P1-050, P1-051, P1-053, P1-058.
4. **Allowed paths** — `tools/golden/{run_golden.py,adversarial.py}`, `fixtures/GOLDEN_MANIFEST.json`, `Makefile` (golden), `.github/workflows/ci.yml` (golden job), `.gitignore`, docs/registers.
5. **Forbidden changes** — No golden is regenerated or loosened; no kernel behaviour changed to make a case pass; no tolerance or acceptance value introduced.
6. **Contracts and schemas** — `phase1-golden-report/0.1`, `adversarial-report/0.1`, `golden-manifest/0.1`.
7. **Fixtures** — All committed synthetic fixtures; adversarial inputs are generated at run time from them (no hostile binaries committed).
8. **Implementation approach** — Eleven suites: fixture digest manifest; Rust kernel goldens; 10,000-command replay; kernel CLI goldens (verify, production report, byte-identical DXF export and round-trip report, deterministic synthetic package); contracts/OpenAPI drift; crate boundaries; web tests; AI evaluation; PostgreSQL 18 migrations + two-tenant RLS; API integration (authz/OIDC negatives, tenant isolation, approval and release gates, audit, sync conflicts); 29-case kernel adversarial corpus (container, integrity, path traversal, zip bomb, entry flood, deep JSON, NaN/overflow/huge coordinates, duplicate IDs, open loop, self-intersection, binary/truncated/garbage DXF, entity flood, missing units, AI plan with coordinates) run under a 1 GiB memory ceiling and 20 s limit, requiring no panic/signal/hang and a structured refusal. Missing prerequisites are reported as skipped and fail the gate.
9. **Tests** — The suite itself; CI job `Phase 1 golden + adversarial suite (make golden)` uploads the three reports.
10. **Commands that must pass** — `make golden` (locally with GOLDEN_PYTHON/GOLDEN_CARGO_ARGS for the offline toolchain); `ruff check/format tools`; `mypy --strict tools/golden`.
11. **Security/privacy impact** — Adversarial inputs never touch the network or user data; reports contain no body data.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Golden fixture changes require `--update-manifest` and a human review of the diff; the AI must not refresh the manifest to hide a regression.
15. **Required completion evidence** — COMPLETION_REPORT.md; CI run ID in RELEASE_EVIDENCE_REGISTER.md.
