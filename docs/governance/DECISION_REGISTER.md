# Decision Register

Records architecture, governance, and implementation decisions. Each decision
must cite the controlling authority under which it was made.

| ID | Date | Decision | Authority | Rationale | Supersedes | Status |
|---|---|---|---|---|---|---|
| D-0001 | 2026-08-11 | Adopt the MOI authority order as the repository governance hierarchy | MOI §2 | First governance decision; establishes the authority order for all subsequent work | — | Accepted |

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