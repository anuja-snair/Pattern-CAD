# Release Evidence Register

Records gate evidence for each phase and sprint. Per MOI §11, evidence states
range from SPECIFIED through PRODUCTION_READY. AI models may advance work only
as far as AI_IMPLEMENTED_PENDING_HUMAN_REVIEW.

| Phase | Sprint | Gate | Evidence Type | Command | Result | Human Approval | Status |
|---|---|---|---|---|---|---|---|
| Phase 1 | Sprint 1 | Reproducible foundation | Local command execution (cloud container) | make preflight; pytest tests/db (PG16) | Passed with toolchain deviations A-0007/A-0008; GitHub CI not yet executed (A-0006) | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |
| Phase 1 | Sprint 2 | CGDM and .pattx | Local command execution (cloud container) | cargo test (domain 37, geometry 20, validation 5, commands 21, pattx 19, workspace 8); 10k replay golden; pattx golden digest | Passed; cross-platform goldens pending CI (A-0006) | None | AI_IMPLEMENTED_PENDING_HUMAN_REVIEW |


## Schema

| Column | Description |
|---|---|
| Phase | Phase number |
| Sprint | Sprint number |
| Gate | Gate description |
| Evidence Type | Command / Test / Checksum / Workflow Recording / Human Approval |
| Command | Exact command executed |
| Result | Exact result output |
| Human Approval | Name and date of human approval (or PENDING) |
| Status | Passed / Failed / Skipped / Pending |