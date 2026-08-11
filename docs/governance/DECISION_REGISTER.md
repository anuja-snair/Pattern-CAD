# Decision Register

Records architecture, governance, and implementation decisions. Each decision
must cite the controlling authority under which it was made.

| ID | Date | Decision | Authority | Rationale | Supersedes | Status |
|---|---|---|---|---|---|---|
| D-0001 | 2026-08-11 | Adopt the MOI authority order as the repository governance hierarchy | MOI §2 | First governance decision; establishes the authority order for all subsequent work | — | Accepted |
| D-0002 | 2026-08-12 | Claude Code acts as primary implementer for P1-002 onward, in addition to its existing Independent Reviewer role, by explicit Product Owner instruction | Product Owner direct instruction | MOI §6/§7 requires cross-model review for high-risk work; low-risk issues (toolchain, docs, config) may proceed with Claude Code self-review, but this creates a self-review gap the Product Owner should be aware of for any future high-risk issue (geometry, `.pattx`, tenant/RLS, auth, AI tool interfaces, migrations) | — | Accepted |
| D-0003 | 2026-08-12 | P1-002 root manifests (`Cargo.toml`, `package.json`) point only at a placeholder `tools/toolchain_probe/{rust,node,python}` package, not at real `crates/`/`apps/`/`services/`/`packages/` skeletons | Phase 1 pack "Mandatory initial sequence" step 3 vs. P1-001's forbidden-paths list (crates/apps/services/packages skeletons reserved for P1-004/005/006/007/008/009) | Real lockfiles cannot be generated from empty workspaces; the probe package resolves the tension without pre-empting later, dependency-owning issues | — | Accepted |

## Schema

| Column | Description |
|---|---|
| ID | Unique decision identifier (D-NNNN) |
| Date | Date the decision was made (YYYY-MM-DD) |
| Decision | The decision text |
| Authority | Controlling source under which the decision was made |
| Rationale | Why the decision was made |
| Supersedes | ID of a prior decision this one replaces (or —) |
| Status | Proposed / Accepted / Deprecated / Superseded |