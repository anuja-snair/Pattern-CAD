# ISSUE_PACKET — P1-003

## 1. Issue metadata

- Issue ID: P1-003
- Title: CI skeleton — frozen-lock enforcement and Rust format/lint/build across three OSes
- Phase: Phase 1 — Foundation and Synthetic Trouser Vertical Slice
- Sprint: Sprint 1 (Reproducible foundation) / Foundation Sprint F1
- Module: M5 — Desktop, Deployment, QA and Operations (Phase 1 ownership matrix: M5 owns P1-001–003)
- Implementer: Claude Code (see DECISION_REGISTER D-0002)
- Reviewer: Claude Code self-review (low-risk; CI config only, no domain logic — see D-0002 self-review gap note)
- Dependencies: P1-002 (toolchain pinning + lockfiles — complete, commits `2f3c85d`, `9cdbc3f`)
- Blocks: nothing directly, but every later issue benefits once this actually runs (requires a GitHub remote — see §9)
- Risk class: Low (CI configuration only; no product code, no secrets, no deploy credentials)
- Release state target: SCAFFOLDED

## 2. Objective

Add the pull-request CI workflow skeleton scoped to exactly what is verifiable with the current repo contents: lockfile/toolchain drift detection (Rust, Node, Python) and Rust format/lint/build. Explicitly defer the CI pipeline items that require content which doesn't exist yet (TypeScript source, Python service source, database migrations, Docker Compose, contracts) to the issues that add that content, rather than writing steps that would trivially no-op and falsely look like coverage.

## 3. Controlling requirements (authority order)

1. Phase 0 Master DPR — determinism/reproducibility invariants.
2. Phase 1 Implementation Launch Pack, "CI/CD and Docker Configuration" — Pull-request CI items 1–8 — and Foundation spec FND-120 (CI gates).
3. No machine-readable contracts yet.
4. This issue packet.
5. P1-002's completion report, which recommended this issue and scoped it to "frozen locks, format/lint/type/compile checks... achievable before any domain code exists."

## 4. Scope decision — which of the 8 pack-specified PR-CI items are in and out

| # | Pack item | In this issue? | Why |
|---|---|---|---|
| 1 | Lock/toolchain and generated-file drift | **Yes** | Real locks exist (P1-002); drift is genuinely checkable now |
| 2 | Rust format, lint, unit/property/architecture tests | **Partially** — format + lint + build, on the one real (placeholder) crate. No unit/property/architecture tests yet — there is no domain logic to test | Meaningful today only against the toolchain-probe crate |
| 3 | TypeScript install/type/lint/test/build | **Deferred to P1-005/008/009** | No TypeScript source exists beyond an empty placeholder package with no code, config, or scripts |
| 4 | Python lock, Ruff/type/tests | **Lock check only** (folds into item 1); Ruff/type/tests deferred to P1-006/007 | No Python source exists beyond an empty placeholder package |
| 5 | JSON Schema/OpenAPI/event structural checks | **Deferred** | `contracts/` doesn't exist yet |
| 6 | Migration on clean PostgreSQL 18 + pgvector, two-tenant RLS tests | **Deferred** | `migrations/` and the dev DB stack don't exist yet |
| 7 | Docker Compose configuration and service smoke | **Deferred** | `deploy/compose/` doesn't exist yet |
| 8 | Secret/dependency/licence/SBOM scan | **Secret scan only, added now** | Cheap, valuable from day one, and does not depend on any later infrastructure; dependency/licence/SBOM scanning is more meaningful once real dependencies exist beyond the toolchain probes, so that part is deferred |

Each deferred item is marked with a comment in `ci.yml` naming the issue expected to add it, so the gap is visible in the workflow file itself, not just in this packet.

## 5. Allowed paths

- `.github/workflows/ci.yml` (new)
- `docs/issues/P1-003/ISSUE_PACKET.md`, `docs/issues/P1-003/COMPLETION_REPORT.md`
- `docs/governance/ASSUMPTION_REGISTER.md` (record that the workflow is authored and locally validated but not yet executed by real GitHub Actions, since no remote exists)

## 6. Forbidden paths

- `.github/workflows/release.yml` — separate "Release pipeline" scope, later M5 issue (P1-053–059 range).
- `contracts/`, `migrations/`, `deploy/compose/`, real `apps/`/`services/`/`packages/` — not this issue.
- Any GitHub remote creation, secrets, or repository settings change — no remote exists; out of scope until the Product Owner authorises one.

## 7. Implementation approach

1. Write `.github/workflows/ci.yml` triggered on `pull_request` and `push` to any branch, with a matrix over `ubuntu-latest`, `windows-latest`, `macos-latest` (closing the multi-OS gap A-0005 flagged, once this actually runs).
2. Steps: checkout → install pinned Rust via `rust-toolchain.toml` (rustup respects it automatically) → install pinned Node/pnpm via `actions/setup-node` + `corepack` → install pinned Python via `actions/setup-python` → `cargo build --workspace --locked` (fails on lock drift) → `cargo fmt --check` → `cargo clippy --workspace -- -D warnings` → `pnpm install --frozen-lockfile` → `uv lock --check` (Python lock drift) in `tools/toolchain_probe/python` → a secret-scan step (gitleaks action, no external service/credential required).
3. Validate the YAML locally (`python3 -c "import yaml; yaml.safe_load(open(...))"` or equivalent) since there is no GitHub remote to actually dispatch a real Actions run against.
4. Locally re-run every command the workflow specifies, on this machine, to prove they pass against the current repo content (this is the closest available substitute for an actual CI run until a remote exists).
5. Record the "written and locally validated, not yet executed by real GitHub Actions" limitation.

## 8. Tests / commands that must pass (run locally as a stand-in for real CI)

| # | Command | Expected |
|---|---|---|
| 1 | YAML syntax validation of `ci.yml` | parses without error |
| 2 | `cargo build --workspace --locked` | succeeds, no lock drift |
| 3 | `cargo fmt --check` | no diff |
| 4 | `cargo clippy --workspace -- -D warnings` | no warnings |
| 5 | `pnpm install --frozen-lockfile` | succeeds |
| 6 | `uv lock --check` (in `tools/toolchain_probe/python`) | no drift |

## 9. Known, explicitly recorded limitation

No GitHub remote exists yet (P1-001 deferred remote creation to a future Product-Owner-approved step). This workflow file is therefore **authored and locally validated, but has never actually executed inside GitHub Actions**, and the Windows/macOS/Linux matrix has only been exercised by proxy (local commands run on this session's macOS machine). This does not fully close assumption A-0005 (multi-OS CI verification) — it only removes the "no CI workflow exists at all" gap. Full closure requires a GitHub remote and a real Actions run, which needs Product Owner authorisation.

## 10. Security / privacy impact

Low. The secret-scan step (gitleaks) runs against repo content only, no external service call, no credentials. No product code, no tenant data.

## 11. Migration impact

None.

## 12. Rollback

Delete `.github/workflows/ci.yml`. Nothing depends on it existing yet since it has never run.

## 13. Stop conditions

None triggered.

## 14. Required completion evidence

Exact local commands run in place of real CI, and their output; explicit statement that no real GitHub Actions run has occurred; recommended next issue.
