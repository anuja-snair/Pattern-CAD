# ISSUE_PACKET — P1-002

## 1. Issue metadata

- Issue ID: P1-002
- Title: Pin toolchains and generate dependency locks
- Phase: Phase 1 — Foundation and Synthetic Trouser Vertical Slice
- Sprint: Sprint 1 (Reproducible foundation) / Foundation Sprint F1
- Module: M5 — Desktop, Deployment, QA and Operations (per Phase 1 ownership matrix: M5 owns P1-001–003)
- Implementer: Claude Code (acting as implementer for this issue by explicit Product Owner instruction — see DECISION_REGISTER)
- Reviewer: Claude Code self-review + automated checks (low-risk; toolchain/config only, no domain logic, no geometry, no migrations)
- Dependencies: P1-001 (governance scaffold — complete, commits `9ad7356`, `e1b873a`)
- Blocks: P1-003 (CI skeleton) and, transitively, every later issue that runs `cargo`, `pnpm`, or Python tooling
- Risk class: Low (toolchain pinning and lockfile generation only; no product code, no geometry, no migrations, no AI call)
- Release state target: SCAFFOLDED

## 2. Mutation boundary

Per the Phase 1 Implementation Launch Pack's "Mandatory initial sequence":

1. P1-001 governance files complete (done).
2. Run P1-002 toolchain pinning.
3. Generate and commit `Cargo.lock`, `pnpm-lock.yaml`, and a Python lock using the pinned toolchains.
4. No secrets committed.
5. `make bootstrap` / `make test` / `make compose-check` are NOT yet created — those depend on the full monorepo shape (later issues) and CI (P1-003). P1-002 does not fabricate a `Makefile` with targets it cannot yet satisfy.

## 3. Objective

Pin the frozen Phase 1 toolchain baseline (Node 24.18.0, pnpm 11.21.0, Rust 1.97.1, Python 3.13.x) in repository-controlled files, and generate real, committed lockfiles for each ecosystem — WITHOUT creating the `apps/`, `services/`, `crates/`, or `packages/` skeletons that P1-001 explicitly reserved for later, dependency-owning issues (P1-004/005 for M1 Rust crates, P1-006/007 for M4 services, etc.).

## 4. Controlling requirements (authority order)

1. Phase 0 Master DPR — architectural invariants (no product code yet; determinism/reproducibility is foundational).
2. Phase 1 Implementation Launch Pack — "Frozen toolchain baseline", "Mandatory initial sequence" steps 2–3, Foundation spec FND-020 ("Pin all toolchains and dependencies in repository-controlled files").
3. No machine-readable contracts yet (P1-002 does not touch `contracts/`).
4. This issue packet (P1-002).
5. `docs/governance/AUTHORITY_ORDER.md`, `docs/specification/SPECIFICATION_MANIFEST.md` (provenance discipline established by P1-001, continued here).

## 5. Resolving a real tension with P1-001's forbidden-paths list

P1-001 forbade "`apps/`, `services/`, `crates/`, `packages/` skeletons → P1-005/006/008/009" while simultaneously listing "Cargo.toml/Cargo.lock, package.json/pnpm-lock.yaml/yarn.lock, Python lock → P1-002" as P1-002's own scope. A real `Cargo.lock`/`pnpm-lock.yaml`/Python lock cannot be generated from an empty manifest with no workspace members.

**Resolution adopted for P1-002:** create the root-level manifest files (`Cargo.toml`, `package.json`, `pnpm-workspace.yaml`) as real Rust/Node workspaces, but point their only members at a single, explicitly-labelled **toolchain-probe placeholder** under `tools/toolchain_probe/` (Rust, Node, Python) rather than at `crates/*`, `apps/*`, `services/*`, or `packages/*`. The probe packages contain no logic — only enough structure for `cargo generate-lockfile`, `pnpm install --lockfile-only`, and `uv lock` to succeed. This satisfies "generate and commit real lockfiles using the pinned toolchains" without pre-empting the later issues that own the real crate/app/service skeletons. This resolution is recorded in `docs/governance/DECISION_REGISTER.md`.

## 6. Allowed paths

Root:
- `rust-toolchain.toml`
- `.nvmrc`
- `.python-version`
- `Cargo.toml`, `Cargo.lock`
- `package.json`, `pnpm-lock.yaml`, `pnpm-workspace.yaml`
- `.gitignore` updates only if a new toolchain artifact needs excluding (e.g. `target/`, `node_modules/`)

`tools/toolchain_probe/` (new, placeholder-only, not `apps/`/`services/`/`crates/`/`packages/`):
- `tools/toolchain_probe/rust/Cargo.toml`, `tools/toolchain_probe/rust/src/lib.rs`
- `tools/toolchain_probe/node/package.json`
- `tools/toolchain_probe/python/pyproject.toml`, `tools/toolchain_probe/python/uv.lock`

`docs/`:
- `docs/issues/P1-002/ISSUE_PACKET.md`, `docs/issues/P1-002/COMPLETION_REPORT.md`
- `docs/governance/DECISION_REGISTER.md` (append the resolution above)
- `docs/governance/ASSUMPTION_REGISTER.md` (append the local-machine-only toolchain verification limitation)

## 7. Exact forbidden paths and changes

- Any real `apps/`, `services/`, `crates/*` (other than the toolchain probe), or `packages/` directory with functional code — reserved for P1-004/005/006/007/008/009.
- `contracts/`, `migrations/`, `fixtures/` — not this issue.
- `.github/workflows/*.yml`, `Dockerfile*`, `docker-compose*`, `Makefile`, `justfile` — reserved for P1-003/010.
- Any pattern geometry, coordinate, formula, ease value, tolerance, POM, drafting recipe, alteration rule, or DXF mapping — forbidden always.
- Any `.env`, secret, credential, API key.
- Floating/unpinned dependency versions in the probe manifests — every declared dependency (there are none beyond the language runtime itself) must be intentional, not incidental.

## 8. Implementation approach

1. Verify/install the pinned toolchains locally (Rust 1.97.1 via rustup, pnpm 11.21.0 via corepack/npm, Python 3.13.x via the system package manager) — this is a local development-environment action, not a repository commit.
2. Write `rust-toolchain.toml`, `.nvmrc`, `.python-version` pinning the exact versions.
3. Write the root `Cargo.toml` workspace (single member: `tools/toolchain_probe/rust`) and the probe crate; run `cargo generate-lockfile`.
4. Write the root `package.json` + `pnpm-workspace.yaml` (single member: `tools/toolchain_probe/node`) and the probe package; run `pnpm install --lockfile-only`.
5. Write `tools/toolchain_probe/python/pyproject.toml`; run `uv lock` to produce `uv.lock`.
6. Update `.gitignore` for `target/`, `node_modules/`, `.venv/` if not already covered.
7. Record the resolution (§5) in `DECISION_REGISTER.md` and the CI-verification limitation (§10) in `ASSUMPTION_REGISTER.md`.
8. Commit as the P1-002 implementation commit; then commit the completion report as a second commit (same two-commit discipline P1-001 used).

## 9. Tests / commands that must pass

| # | Command | Expected |
|---|---|---|
| 1 | `rustc --version` | `rustc 1.97.1 ...` |
| 2 | `cargo --version` | `cargo 1.97.1 ...` |
| 3 | `node --version` | `v24.18.0` |
| 4 | `pnpm --version` | `11.21.0` |
| 5 | `python3.13 --version` (or pinned interpreter) | `Python 3.13.x` |
| 6 | `cargo build --workspace` | builds the probe crate with no errors, no domain code |
| 7 | `pnpm install --frozen-lockfile` | succeeds against the committed `pnpm-lock.yaml` |
| 8 | `cd tools/toolchain_probe/python && uv sync` | succeeds against the committed `uv.lock` |
| 9 | `git status --short` after commit | clean |

## 10. Security / privacy impact

None. No network calls beyond package-registry resolution during lock generation (standard for any dependency lock); no tenant data, no AI call, no secrets.

## 11. Migration impact

None.

## 12. Rollback

Revert the two P1-002 commits. Nothing downstream depends on the probe packages except P1-003's CI skeleton, which can be re-pointed at a later toolchain-pinning approach if the probe pattern is rejected at review.

## 13. Stop conditions

None triggered. This issue requires no formula, tolerance, mapping, right, or SME approval — it is pure engineering/tooling.

## 14. Known limitation — recorded in ASSUMPTION_REGISTER

The Phase 1 pack's "Mandatory initial sequence" step 2 says "Run P1-002 on controlled Windows/macOS/Linux CI machines." This session runs on a single local macOS (Apple Silicon) machine with no CI system and no GitHub remote yet (per P1-001, remote creation is explicitly deferred). Toolchain pinning and lockfile generation are therefore verified on macOS only in this pass. Windows/Linux verification is deferred to P1-003 (CI skeleton) once a remote and CI runners exist — this is recorded as an open item, not silently dropped.

## 15. Required completion evidence

Exact commands run and their output; the two commit hashes; an explicit note of the macOS-only verification limitation; recommended next issue.
