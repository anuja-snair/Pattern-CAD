# Branch Protection Policy

## Intended policy (documented; not enforced by local Git)

This policy is a statement of intent. Local Git cannot enforce branch protection.
Actual enforcement requires a GitHub remote with branch-protection rulesets
configured — deferred until after local P1-001 validation and a separate
explicit instruction.

## Protected branches

- `main` — accepted release evidence. No direct commits. No force-push.
- `develop` — integrated work. No force-push.

## Issue branches

- Named `issue/<ISSUE_ID>` (e.g. `issue/P1-001`).
- Created from `develop` (or `main` for the first issue).
- Merged into `develop` after review.
- Deleted after merge.

## Commit rules

- Every commit message must include the issue ID.
- No force-push to protected branches.
- No destructive resets.
- Never delete user work to resolve a conflict.
- Never commit credentials or `.env` secrets.
- Commit lockfiles.
- Pin production dependencies and container images.

## Merge gates

- All required tests pass.
- No failing contract-drift checks.
- Required reviewers approved (per issue packet).
- Completion report produced.
- No unresolved S0/S1 findings.

## Enforcement status

| Rule | Local Git | GitHub Remote |
|---|---|---|
| Branch naming convention | Manual discipline | Not yet configured |
| No force-push to protected | Cannot enforce | Pending remote + ruleset |
| Commit message format | Manual discipline | Not yet configured |
| Required reviewers | Cannot enforce | Pending remote + ruleset |
| Merge gates | Manual discipline | Pending CI + ruleset |

**Status: DOCUMENTED, NOT ENFORCED. Pending GitHub remote creation and branch-protection configuration.**