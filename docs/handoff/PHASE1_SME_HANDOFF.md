# Phase 1 → Phase 2 handoff for the Pattern SME

**Status:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`. This package asks a Pattern SME
and the Product Owner for two decisions:

1. Do they accept the Phase 1 software demonstration?
2. Do they authorise the Phase 2 production-rule phase by supplying and approving
   the real pattern-engineering pack in `docs/13_PATTERN_SME_INPUT_TEMPLATE.md`?

**Neither decision can be made by the AI.** Until named humans sign below, Phase 2
has not started (R-0003, R-0004).

## 1. What Phase 1 is, and is not

Phase 1 proves software behaviour end to end on a **synthetic** trouser. It does not
prove tailoring correctness. Every asset is labelled `SYNTHETIC_NOT_FOR_PRODUCTION`,
and the system refuses to mark any of them `production_ready`.

```text
text/manual intake → confirmed BodyProfile + StyleSpec
→ authorised mock block / recipe / rules → validated GenerationPlan (AI proposes IDs only)
→ deterministic Rust commands → .pattx package
→ geometry / POM / seam report → review and approval workflow → pilot DXF + loss report
→ immutable SaaS revision → offline queue, branch on conflict, recovery
```

| Proven (with executed evidence) | Not proven (needs the SME pack) |
|---|---|
| Deterministic, cross-platform geometry: byte-identical goldens on Linux, Windows and macOS, and a 10,000-command replay | Any trouser block, drafting method or fit |
| AI cannot inject coordinates or formulas: plans carry IDs only and are checked by the kernel | Measurement definitions and plausible ranges (SME-0002) |
| Production gate: a revision needs a passing production report and no synthetic label | POM definitions and tolerances (SME-0001, SME-0004) |
| Tenant isolation (RLS) and an audit trail without body data | Seam pairs and notch matching (SME-0007) |
| DXF Inspector with explicit units, export through our own documented profile, and a semantic round trip | Gerber / Optitex compatibility (SME-0006, R-0011) |
| Offline edits are never lost: the queue persists, a conflict creates a branch, and the drill restores byte-identical artifacts | Alteration formulas and precedence (Gate zero) |
| Hostile inputs are refused safely: 29-case adversarial corpus | Text-intake accuracy on real customers (SME-0005) |

## 2. Demonstration script (about 30 minutes)

Run the demonstration from a checkout of branch `phase-1` on a machine that passes
`make doctor`.

| # | Step | How | What the SME should see |
|---|---|---|---|
| 1 | Start | `make dev` (API plus web, development identity), or `make private-up` (private edition, evaluation mode) | Web app at the printed address, with a synthetic banner |
| 2 | Measurement intake | Measurements screen; paste a free-text description | Extracted values are proposals with sources; nothing is saved until the operator confirms; unknown terms trigger clarification |
| 3 | Style intake | Style screen | Only allowlisted synthetic options are shown; geometry-affecting options are marked |
| 4 | Plan review | Plan screen | The plan lists block, recipe and rule **IDs**; there are no coordinates; the kernel check result is shown |
| 5 | Generation and validation | Validation screen | POM and seam table, blocking findings and the warning "synthetic catalogue — not production" |
| 6 | Approval | Approval screen; try *production ready* | Refused with `validation_required` or the synthetic restriction; the refusal is audited |
| 7 | CAD viewport | Workspace; zoom 100 % → 400 % → 1600 %; move an anchor; undo | Smooth zoom; the move is previewed then committed by the kernel; the inspector shows the anchor |
| 8 | DXF | Interchange screen: inspect a DXF without units, then choose units; export | The inspector refuses to guess units; export shows the loss report and round-trip checks |
| 9 | Offline | `pattern-kernel sync … status` / enqueue (see `services/api/tests/test_offline_sync.py`) | Two offline edits to one parent produce a branch, not an overwrite |
| 10 | Evidence | `make golden` | 11 suites pass; the report is written to `golden-report.json` |

The desktop app (`make desktop-dev`, or an UNSIGNED pilot build from the
*Desktop pilot installers* workflow) shows the same screens. It uses the local
Rust kernel.

## 3. Evidence index

All gate evidence is in `docs/governance/RELEASE_EVIDENCE_REGISTER.md`, which
holds the workflow run IDs and commits. Per-issue packets and completion reports
are in `docs/issues/P1-0NN/`. Open review debt is in
`docs/governance/HUMAN_REVIEW_DEBT.md`.

| Sprint 6 exit criterion | State |
|---|---|
| AI-enabled and AI-disabled vertical slices pass | Passed in CI: API integration and AI evaluation |
| Offline edit, queued sync, branch conflict and recovery lose no work | Passed: `test_offline_sync`, plus the restore drill |
| Private install / upgrade / backup / restore / uninstall pass | Automated drill (P1-058); see the register for the latest result |
| Signed Windows and signed/notarised macOS pilot artifacts | **Not met.** No signing material exists (R-0013). Only UNSIGNED verification builds are produced |
| Multi-architecture images, SBOM / provenance and full golden suite pass | Images built for amd64 and arm64 with SBOM and provenance (P1-055); golden suite (P1-059) |
| Pattern SME accepts the demonstration and supplies the Phase 2 pack | **Pending this handoff** |

## 4. Open items that need named humans

| ID | Owner needed | Item |
|---|---|---|
| R-0004 / Gate zero | Pattern SME + Product Owner | Approved block, measurement protocol, ease policy, POM definitions, rule formulas and precedence, fitting evidence, commercial rights |
| SME-0001…0007 | Pattern SME | See `SME_REQUIRED_REGISTER.md`; each one maps to a section of the input template |
| R-0009 | Product Owner + security | Identity provider. The private edition stays in evaluation mode until one is chosen |
| R-0010 | Product Owner + privacy | Production AI provider and data-processing terms. AI is disabled by default |
| R-0011 | Product Owner | Lawfully obtained Gerber 14.2 / Optitex 2022 sample files and settings |
| R-0012 | Platform owner | SaaS environment for the SaaS backup and restore drill |
| R-0013 | Product Owner + release owner | Code-signing certificates and the notarisation account |
| HUMAN_REVIEW_DEBT | Security, platform and QA reviewers | Every High-risk issue was self-reviewed only |

## 5. Clean-room note

No Gerber or Optitex code, file, UI or format specification was used. A copy of
vendor software found in the source folder was deliberately not opened or used.
Any vendor samples for Phase 2 must come from a licensed installation, under the
Product Owner's rights review.

## 6. Decisions requested

| # | Decision | Pattern SME | Product Owner | Date |
|---|---|---|---|---|
| 1 | Phase 1 software demonstration accepted (or the list of required changes) | PENDING | PENDING | |
| 2 | Phase 2 pattern-engineering pack supplied and approved (`docs/13_PATTERN_SME_INPUT_TEMPLATE.md`) | PENDING | PENDING | |
| 3 | Phase 2 production-rule phase authorised | PENDING | PENDING | |
