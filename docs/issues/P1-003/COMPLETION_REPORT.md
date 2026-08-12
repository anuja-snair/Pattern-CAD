# COMPLETION_REPORT — P1-003

## Summary

- Issue ID: P1-003
- Title: CI skeleton — frozen-lock enforcement and Rust format/lint/build across three OSes
- Implementer: Claude Code
- Reviewer: Claude Code self-review (low-risk; CI config only — see DECISION_REGISTER D-0002 self-review gap note)
- Implementation commit: `6f824d6`
- Completion-report commit: *not yet committed — captured after second commit*

## Files created

- `.github/workflows/ci.yml`
- `docs/issues/P1-003/ISSUE_PACKET.md`
- `docs/issues/P1-003/COMPLETION_REPORT.md` (this file)

## Registers updated

- `docs/governance/ASSUMPTION_REGISTER.md` — A-0005 marked "partially addressed"; A-0006 added (the workflow exists and is locally verified command-by-command, but has never executed inside real GitHub Actions, since no remote exists).

## Contracts changed

None.

## Migrations

None.

## Commands executed and results (local stand-in for real CI — see limitation below)

| # | Command | Result |
|---|---|---|
| 1 | YAML parse of `ci.yml` (`yaml.safe_load`) | Parses OK. Top-level keys `['name', True, 'jobs']` — the `True` key is YAML's well-known parsing of the bare `on:` mapping key as a boolean; this is a cosmetic YAML quirk that GitHub Actions itself handles correctly (it is documented upstream behavior, not a bug in this file) |
| 2 | `rustup component add rustfmt clippy` | Installed |
| 3 | `cargo build --workspace --locked` | `Finished` — no lock drift |
| 4 | `cargo fmt --check` | No output — no formatting diff |
| 5 | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished` — no warnings |
| 6 | `pnpm install --frozen-lockfile` | `Already up to date` — no lock drift |
| 7 | `cd tools/toolchain_probe/python && uv lock --check` | `Resolved 1 package` — no lock drift |

## Tests added

None (CI configuration is the deliverable; there is no application code to unit-test yet).

## Security/privacy impact

Low. The `secret-scan` job in `ci.yml` runs `gitleaks/gitleaks-action@v2` against repo content only — no external service call, no credentials required, no tenant data. `GITLEAKS_ENABLE_UPLOAD_ARTIFACT: false` set explicitly so nothing leaves the runner.

## Determinism impact

None directly. Strengthens the reproducibility precondition (lock drift now fails a CI check once the workflow actually runs) that later determinism guarantees will depend on.

## Known limitations

1. **No real GitHub Actions execution has occurred.** This is the central, explicitly-flagged limitation of this issue (recorded as A-0006). No GitHub remote exists yet — P1-001 deferred remote creation pending Product Owner authorisation, and that has not changed. The workflow file is syntactically valid and every command in it has been run locally on this session's macOS machine and passed, but the 3-OS matrix (`ubuntu-latest`, `windows-latest`, `macos-latest`) has only been exercised by proxy — actual Windows and Linux GitHub-hosted runners may surface path-separator, line-ending, or tool-availability differences that a single local macOS run cannot catch (e.g. `rustup show` behavior, corepack availability, gitleaks-action runner compatibility).
2. Per the issue packet's §4 scope table, CI pipeline items 3–7 from the Phase 1 pack (TypeScript lint/test/build, Python Ruff/type/tests beyond lock-drift, JSON Schema/OpenAPI structural checks, migration/RLS tests, Docker Compose smoke) are deliberately not implemented — they would be no-op steps against content that doesn't exist yet. Each is commented in `ci.yml` with the issue expected to add it.
3. Dependency/licence/SBOM scanning (pack item 8, partial) is deferred until real (non-placeholder) dependencies exist — running it against two empty placeholder packages would produce no meaningful signal.
4. No `release.yml` — out of scope; that is a separate, later M5 issue.

## Unresolved decisions

### OWNER_REQUIRED

- Whether/when to create the GitHub remote so this workflow can actually execute. P1-001 recorded "approved: after local P1-001 validation" as the timing decision; that condition has now been satisfied (P1-001 and P1-002 are both committed and locally validated), so this is ready for a Product Owner go-ahead whenever convenient — not blocking further local-only issue work.

## Rollback

Delete `.github/workflows/ci.yml`. Nothing depends on it since it has never executed.

## Recommended next issue

Two independent, unblocked options exist (per the Phase 1 ownership matrix, both are M5-owned and don't depend on a GitHub remote or SME/legal input):

- **P1-009 or P1-010** (M5 range P1-009/010/020) — likely Docker/Compose or desktop-packaging foundation groundwork; exact scope needs the specific issue definition, which was not fully materialised in the read specification excerpts available this session.
- Alternatively, begin the **M1 Rust domain crate skeleton (P1-004/005)** now that the toolchain and lock infrastructure exist, since M1 is the next dependency in the critical path toward the Sprint 1 gate ("A real/sanitised trouser project opens, moves a semantic point, undoes, saves atomically and reopens").

Given the Sprint 1 gate's actual acceptance criteria (FND-150) require a working CGDM + command envelope before anything else is testable, **P1-004/005 (CGDM v0.1 domain crate + minimal geometry types) is the higher-leverage next step** and is recommended over further CI/deployment work at this point.

## Product Owner approval

- [ ] Sprint 1 gate bullet 1 (extended) accepted
- Signature / date: _______________
