# COMPLETION_REPORT — P1-002

## Summary

- Issue ID: P1-002
- Title: Pin toolchains and generate dependency locks
- Implementer: Claude Code
- Reviewer: Claude Code self-review (low-risk; see DECISION_REGISTER D-0002 for the self-review gap this creates)
- Implementation commit: `2f3c85d`
- Completion-report commit: *not yet committed — captured after second commit*

## Files created

### Root (6)
- rust-toolchain.toml
- .nvmrc
- .python-version
- Cargo.toml
- package.json
- pnpm-workspace.yaml

### tools/toolchain_probe/ (5, placeholder only — see DECISION_REGISTER D-0003)
- tools/toolchain_probe/rust/Cargo.toml
- tools/toolchain_probe/rust/src/lib.rs
- tools/toolchain_probe/node/package.json
- tools/toolchain_probe/python/pyproject.toml
- tools/toolchain_probe/python/uv.lock

### Generated lockfiles (2, at repo root)
- Cargo.lock
- pnpm-lock.yaml

### docs/ (2)
- docs/issues/P1-002/ISSUE_PACKET.md
- docs/issues/P1-002/COMPLETION_REPORT.md (this file)

### Registers updated (2)
- docs/governance/DECISION_REGISTER.md (D-0002, D-0003 appended)
- docs/governance/ASSUMPTION_REGISTER.md (A-0004 marked partially Confirmed; A-0005 appended)

**Total: 15 new files, 2 registers updated.**

## Contracts changed

None.

## Migrations

None.

## Toolchain state (local machine, verified this session)

| Tool | Pinned | Installed | Action taken |
|---|---|---|---|
| Rust | 1.97.1 | none → 1.97.1 | Installed via rustup (`rustup-init.sh -y --default-toolchain 1.97.1 --profile minimal`) |
| Node | 24.18.0 | 24.18.0 | Already matched — no action |
| pnpm | 11.21.0 | 11.20.0 → 11.21.0 | `npm i -g pnpm@11.21.0 --force` |
| Python | 3.13.x | 3.9.6 system + none at 3.13 → 3.13.15 | Installed via `brew install python@3.13` |
| uv | (not pinned by spec; used as the Python lock tool) | none → 0.12.3 | Installed via `brew install uv` |

## Commands executed and results

| # | Command | Result | Classification |
|---|---|---|---|
| 1 | `rustc --version` | `rustc 1.97.1 (8bab26f4f 2026-07-14)` | passed |
| 2 | `cargo --version` | `cargo 1.97.1 (c980f4866 2026-06-30)` | passed |
| 3 | `node --version` | `v24.18.0` | passed |
| 4 | `pnpm --version` | `11.21.0` | passed |
| 5 | `python3.13 --version` | `Python 3.13.15` | passed |
| 6 | `cargo generate-lockfile` | `Cargo.lock` written | passed |
| 7 | `cargo build --workspace` | `Finished dev profile [unoptimized + debuginfo] target(s)` — probe crate only, no domain code | passed |
| 8 | `pnpm install --lockfile-only` | `pnpm-lock.yaml` written, 2 workspace projects (root + probe) | passed |
| 9 | `pnpm install --frozen-lockfile` (re-check) | `Lockfile passes supply-chain policies`, `Already up to date` | passed |
| 10 | `uv lock` (in tools/toolchain_probe/python) | `Resolved 1 package` — `uv.lock` written | passed |
| 11 | `uv sync` (re-check) | `Resolved 1 package`, `Checked in 0.31ms` | passed |
| 12 | `git status --short` after implementation commit | clean | passed |

## First attempt that failed and was corrected

`uv sync` initially failed because the placeholder `pyproject.toml` declared a `[build-system]` (hatchling) with no source package to build (`ModuleNotFoundError`-style hatchling build failure — no `src/` layout existed, correctly, since this is a placeholder with no code). Fixed by removing the build-system declaration and setting `[tool.uv] package = false`, marking the placeholder as a non-package (application-style) project — appropriate since it has zero dependencies and exists only to prove the lock mechanism. Recorded here rather than silently corrected, per MOI §6 Step 5 ("never state 'tests should pass'" — report exactly what happened, including the first failure).

## Tests added

None — no domain code exists yet to unit test. The "tests" for this issue are the toolchain-version and lockfile-generation commands above.

## Security/privacy impact

None. No secrets, no network access beyond standard package-registry resolution during lock generation (Rust crates.io index, npm registry, PyPI — all public, no private packages), no tenant data, no AI calls.

## Determinism impact

None yet — no geometry or domain code exists. Establishes the reproducibility precondition (pinned toolchains + committed lockfiles) that later determinism guarantees depend on.

## Known limitations

1. **macOS-only verification** (A-0005). The Phase 1 pack's mandatory sequence calls for "controlled Windows/macOS/Linux CI machines"; this session has only a single local macOS (Apple Silicon) machine and no CI/GitHub remote yet. Windows/Linux verification is deferred to P1-003.
2. The root `Cargo.toml`/`package.json` workspaces contain only the placeholder `tools/toolchain_probe/*` packages (D-0003), not the real `crates/`/`apps/`/`services/`/`packages/` skeletons — those remain P1-004/005/006/007/008/009's scope, unchanged from P1-001's forbidden-paths list.
3. PostgreSQL 18.4 + pgvector 0.8.2 (also part of the frozen baseline) is not installed or verified in this pass — deferred to the issue that stands up the local development database (likely bundled with P1-006/007 or a dedicated dev-stack issue).
4. `uv` itself is not part of the Phase 1 pack's named toolchain baseline; it was chosen as the Python lock tool because it is fast, single-binary, and produces a standard `uv.lock`. This tool choice is not yet ratified by an ADR — flagged here, not hidden.

## Unresolved decisions

### OWNER_REQUIRED

None new for P1-002.

### Recorded, not blocking

- Whether `uv` is the right long-term Python dependency manager for `services/api` and `services/ai-orchestrator` (P1-006/007) is an open tooling choice, not decided by this issue. Recommend an ADR before P1-006/007 if a different tool (Poetry, pip-tools) is preferred.

## Rollback

Revert the two P1-002 commits. Nothing downstream depends on the probe packages except future CI configuration (P1-003), which can point at a different toolchain-pinning mechanism if the probe-package pattern is rejected at review.

## Recommended next issue

**P1-003: CI skeleton (M5).** Depends on P1-002 (complete). Adds `.github/workflows/*.yml` enforcing frozen locks, format/lint/type/compile checks (FND-120 items 1, 5, 9 — the items achievable before any domain code exists), and extends toolchain verification to Windows/Linux runners, closing the A-0005 gap. Does not yet require `contracts/`, `migrations/`, or domain crates.

## Product Owner approval

- [ ] Sprint 1 gate bullet 1 (extended) accepted
- Signature / date: _______________
