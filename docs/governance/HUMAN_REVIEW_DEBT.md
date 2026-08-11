# Human Review Debt

Per MOI §9, every AI-implemented item that requires human review is recorded here.
Human-review debt does not necessarily block synthetic development. It DOES block
production claims where the missing review concerns pattern accuracy, fit, DXF
factory compatibility, security, privacy, financial settlement, destructive
migrations, or production release.

| Issue | Component | Risk | AI Implementer | AI Reviewer | Automated Evidence | Required Human Reviewer | Reason | Blocks Pilot | Blocks Production | Blocks GA |
|---|---|---|---|---|---|---|---|---|---|---|
| — | — | — | — | — | — | — | — | — | — | — |

*No human-review debt recorded yet. P1-001 is low-risk governance work; no high-risk
AI-implemented code exists.*

## Schema

| Column | Description |
|---|---|
| Issue | Issue ID |
| Component | Affected component |
| Risk | Risk level (Low / Medium / High / Critical) |
| AI Implementer | AI model that implemented the work |
| AI Reviewer | AI model that reviewed the work |
| Automated Evidence | Automated tests/checks that passed |
| Required Human Reviewer | Role required (Pattern SME / Security / Legal / etc.) |
| Reason | Why human review is necessary |
| Blocks Pilot | Yes / No |
| Blocks Production | Yes / No |
| Blocks GA | Yes / No |