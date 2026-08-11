# ISSUE_PACKET — P1-001

## 1. Issue metadata

- Issue ID: P1-001
- Title: Establish repository governance and ownership
- Phase: Phase 1 — Foundation and Synthetic Trouser Vertical Slice
- Sprint: Sprint 1 (Reproducible foundation)
- Module: M5 — Desktop, Deployment, QA and Operations
- Implementer profile: GLM 5.2 (repository custodian / governance lead)
- Reviewer: GLM 5.2 self-review + automated checks (low-risk governance/documentation)
- Dependencies: none (root of the 60-issue graph)
- Blocks: P1-002 (pin toolchains + lockfiles), and transitively all later issues
- Risk class: Low (documentation/governance only; no code, no geometry, no secrets, no migrations)
- Release state target: SCAFFOLDED (governance scaffold; no code to test)

## 2. Mutation boundary

- REVIEW of this packet is read-only. No file is created, modified, or deleted during review.
- IMPLEMENTATION of P1-001 (only after explicit Product Owner approval) performs, in order:
  (a) create the clean `pattern-cad` directory;
  (b) initialise a LOCAL Git repository (`git init -b main`) — this IS part of P1-001;
  (c) create and check out an `issue/P1-001` branch;
  (d) write the approved governance files;
  (e) validate them;
  (f) commit them on `issue/P1-001` as the implementation commit;
  (g) finalise the completion report with the implementation commit hash;
  (h) commit the completion report as a second commit;
  (i) capture the completion-report commit hash AFTER committing.
- No GitHub remote is created during P1-001.

## 3. Objective

Establish the governance, ownership and specification-provenance scaffold for the
`pattern-cad` repository, WITHOUT writing product code, lockfiles, application
skeletons, SQL migrations, or CI build logic. This packet defines the authority
order, registers, ADR/PR/issue-packet templates, human-review-debt register, a
reduced Pattern-Master intake index, branch-protection policy documentation, and
portable specification provenance.

## 4. Controlling requirements (authority order)

1. Phase 0 Master DPR (Pattern_CAD_v3_Revised_DPR_and_LLM_Handoff) — architectural invariants.
2. Phase 1 Implementation Launch Pack — P1-001 row + "Mandatory initial sequence" step 1
   + Sprint-1-gate bullet 1 ("Governance, ownership and ADR/PR templates approved").
3. Machine-readable contracts and approved ADRs — none yet; P1-001 seeds the ADR log only.
4. This issue packet (P1-001).
5. Source/tests — none in this issue.
6. Analysis docs (Implementation_Analysis.md, DeepSeek Implementation Plan) — informative only;
   do NOT supersede the Phase 1 pack.

P1-001 acceptance is ONLY Sprint-1-gate bullet 1 plus the MOI governance artifacts.
Sprint-1-gate bullets 2-5 and Phase-1 overall acceptance are explicitly out of scope (§19).

## 5. PROPOSED ALLOWED PATHS — OWNER APPROVED

The Product Owner approved this list as the controlling P1-001 mutation boundary on
2026-08-11. If a genuinely authoritative P1-001 issue file is later found, stop and
compare it before allowing it to supersede this approved list.

Root:
- README.md
- .gitignore
- .editorconfig

.github/ governance (templates + one CODEOWNERS; NO build workflows):
- .github/CODEOWNERS
- .github/PULL_REQUEST_TEMPLATE.md
- .github/ISSUE_TEMPLATE/issue-packet.md
- .github/ISSUE_TEMPLATE/adr.md
- .github/ISSUE_TEMPLATE/completion-report.md
- .github/BRANCH_PROTECTION_POLICY.md

docs/ governance:
- docs/governance/AUTHORITY_ORDER.md
- docs/governance/DECISION_REGISTER.md
- docs/governance/SME_REQUIRED_REGISTER.md
- docs/governance/RISK_REGISTER.md
- docs/governance/ASSUMPTION_REGISTER.md
- docs/governance/RELEASE_EVIDENCE_REGISTER.md
- docs/governance/HUMAN_REVIEW_DEBT.md
- docs/governance/CLEAN_ROOM_POLICY.md
- docs/adr/README.md
- docs/adr/adr-template.md
- docs/issues/ISSUE_PACKET_TEMPLATE.md
- docs/issues/COMPLETION_REPORT_TEMPLATE.md
- docs/issues/P1-001/ISSUE_PACKET.md
- docs/issues/P1-001/COMPLETION_REPORT.md (finalised at completion)

docs/specification/ (portable provenance):
- docs/specification/SPECIFICATION_MANIFEST.md
- docs/specification/AUTHORITY_SOURCES.json
- docs/specification/checksums.sha256

sme_intake/ (reduced scope):
- sme_intake/README_FIRST.md
- sme_intake/trouser/README_FIRST.md
- sme_intake/trouser/INTAKE_INDEX.md

## 6. Exact forbidden paths and changes

Forbidden (belong to later issues):
- Cargo.toml/Cargo.lock, package.json/pnpm-lock.yaml/yarn.lock, Python lock → P1-002.
- apps/, services/, crates/, packages/ skeletons → P1-005/006/008/009.
- migrations/*.sql and any RLS test → P1-007.
- .github/workflows/*.yml (ci.yml, release.yml), Dockerfile*, docker-compose*, Makefile,
  justfile → P1-003/010.
- OpenAPI/JSON-Schema/event contract content beyond a pointer/README → later sprints.
- A root-level CODEOWNERS — exactly one CODEOWNERS file is allowed, at .github/CODEOWNERS.
- Any pattern geometry, coordinate, formula, ease value, tolerance, POM, drafting recipe,
  alteration rule, or DXF mapping — forbidden always (MOI §4.3/§4.8).
- Any Gerber/Optitex executable, DLL, proprietary format, UI asset, icon, schema, or doc text
  copied into the repo (MOI §13). Round-trip testing is a FUTURE external-environment
  requirement, not completed evidence.
- Any production value in sme_intake — the intake index lists categories only.
- Any .env, secret, credential, API key — never committed.
- Any file copied from the LLM Handoff workspace, Gerber, Gerber User Guide, reports, or
  generated PDFs into the source repo. docs/specification/ records provenance by reference
  + checksum, NOT by copying the binary sources.

Forbidden meta-changes:
- Weakening any acceptance criterion to pass it.
- Silently changing a contract (none exist; do not pre-create any).
- Creating a GitHub remote before local validation completes.

## 7. Deliverables

1. AUTHORITY_ORDER.md restating MOI §2 hierarchy.
2. Five general governance registers plus HUMAN_REVIEW_DEBT.md (six registers in total),
   empty/seeded with declared schemas, no production values.
3. ADR log README + template (ADR-0000 reserved for the ADR process; no technical ADR decided).
4. PR/issue-packet/completion-report templates matching MOI §6.
5. .github/CODEOWNERS (comment-only placeholder; no valid owner identity configured).
6. .gitignore, .editorconfig, README (governance pointers only).
7. CLEAN_ROOM_POLICY.md (Gerber/Optitex restrictions + future-requirement caveat).
8. BRANCH_PROTECTION_POLICY.md (documented policy; local git cannot enforce).
9. Portable specification provenance: SPECIFICATION_MANIFEST.md, AUTHORITY_SOURCES.json,
   checksums.sha256.
10. sme_intake reduced intake: README_FIRST.md (x2) + trouser/INTAKE_INDEX.md.
    INTAKE_INDEX lists future form categories without production values. Detailed forms
    are a separate bounded follow-up task.
11. P1-001 completion report (finalised at completion, second commit).

No buildable artifact is a deliverable. P1-001 produces documentation + a local git repo only.

## 8. Branch-protection status

- P1-001 DOCUMENTS the intended branch-protection policy in .github/BRANCH_PROTECTION_POLICY.md.
- Local Git CANNOT enforce GitHub branch protection. Enforcement is a GitHub-side feature.
- Actual enforcement remains PENDING until a GitHub remote and permissions exist.
- The policy file is a statement of intent + a future-enforcement checklist.

## 9. Specification provenance

docs/specification/ records the controlling sources by reference + digest, NOT by copying:
- SPECIFICATION_MANIFEST.md: human-readable list of controlling sources.
- AUTHORITY_SOURCES.json: machine-readable equivalent.
- checksums.sha256: SHA-256 digest of each referenced source file (computed from the external
  path in the LLM Handoff workspace; the file is NOT copied).

Non-materialised instructions (conversation-only) are recorded as `non_materialised_instruction`
with `digest: null`.

## 10. Validation checks (P1-001-specific)

Filename-based checks (parenthesised find expressions):
- `find . \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' -o -name '*.sql' \) -not -path './.git/*'` → no matches.
- `find . \( -name 'Cargo.toml' -o -name 'Cargo.lock' -o -name 'package.json' -o -name 'pnpm-lock.yaml' -o -name 'yarn.lock' -o -name 'pyproject.toml' -o -name '*.lock' \) -not -path './.git/*'` → no matches.
- `find . \( -name 'Dockerfile' -o -name 'Dockerfile.*' -o -name 'docker-compose*.yml' -o -name 'Makefile' -o -name 'justfile' \) -not -path './.git/*'` → no matches.
- `find . -path './.github' -not -path './.github/ISSUE_TEMPLATE' -not -path './.github/ISSUE_TEMPLATE/*' -prune -o \( -name '*.yml' -o -name '*.yaml' \) -not -path './.git/*' -print` → no workflow yml.
- `find . -name '*.env' -o -name '.env' -not -path './.git/*'` → no matches.

Structural checks:
- Every file listed in §5 exists at that exact path; no file outside §5 exists (compare
  `find . -type f -not -path './.git/*'` output to §5).
- Exactly one CODEOWNERS file, at .github/CODEOWNERS.
- Six governance registers exist in total (five general + HUMAN_REVIEW_DEBT).
- No binary source (PDF/DOCX/ZIP/PNG) is committed.
- Every checksum in checksums.sha256 corresponds to an actual readable source file.

Production-value check (targeted, not prose-grep):
- grep for explicit numeric-assignment patterns inside sme_intake only:
  `grep -rnE '[0-9]+(\.[0-9]+)?\s*(mm|cm|in)' sme_intake/` → no matches.
- Do NOT grep policy prose for "ease/tolerance/DXF/grade/crotch" — those appear
  legitimately in governance docs.

## 11. Commands to execute

All run inside the pattern-cad repo after files are written:
- The find checks in §10 (each printed with its result).
- `git status --short` (after implementation commit, and again after completion-report commit).
- No make/cargo/pnpm/python/docker is invoked — nothing to build or test in P1-001.

## 12. Acceptance criteria specific to P1-001 (only these gate P1-001)

A. Governance, ownership and ADR/PR templates exist and approved (Sprint-1-gate bullet 1).
B. AUTHORITY_ORDER.md restates MOI §2 hierarchy correctly.
C. Five general governance registers plus HUMAN_REVIEW_DEBT.md (six registers in total)
   exist with declared schemas; empty/seeded only.
D. ADR log + template exist; no technical ADR decided (ADR-0000 reserved).
E. PR/issue-packet/completion-report templates exist and match MOI §6.
F. Exactly one CODEOWNERS at .github/CODEOWNERS; comment-only placeholder, no invented username.
G. sme_intake reduced intake exists (README x2 + INTAKE_INDEX); no production values.
H. CLEAN_ROOM_POLICY records Gerber/Optitex restrictions + future-requirement caveat.
I. BRANCH_PROTECTION_POLICY documents intended policy; states local git cannot enforce.
J. Portable spec provenance exists (manifest + json + checksums); no binaries copied.
K. No forbidden path/file from §6 exists (§10 negative checks pass).
L. No product code, lockfile, skeleton, migration, or CI workflow exists.
M. Completion report produced with exact commands + results.
N. Implementation commit hash recorded in completion report.
O. Completion-report commit hash captured after committing (reported externally, not in the file).
P. Working tree is clean after the second commit (`git status --short` returns empty).

Sprint-1-gate bullets 2-5 are NOT P1-001 acceptance.

## 13. Security/privacy impact

Low. No code, no network, no data store, no AI call, no tenant data.
- .gitignore excludes .env/secrets from the outset.
- CLEAN_ROOM_POLICY prevents future import of Gerber/Optitex proprietary material.
- No body measurements/PII (intake is an index only, no values).
- No ProductionCase, no tenant context (no database).

## 14. Migration impact

None. No database/schema/migration. First migration (0001_foundation.sql) = P1-007.

## 15. Rollback

P1-001 = documentation in a fresh local repo. Rollback = delete the issue/P1-001 branch or
the fresh repo. Nothing else depends on it yet. Fully reversible. No data to restore.

## 16. Stop conditions

Stop and record in DECISION_REGISTER / SME_REQUIRED_REGISTER if:
- A governance decision requires domain/legal/security authority GLM lacks (MOI §1).
- The per-issue allowed-paths conflict with §5 and cannot be reconciled.
- Any requirement would force product code/lockfile/skeleton/migration/CI → stop; those are
  P1-002 onward.
- A missing production value (ease/formula/tolerance/POM) would be needed → stop, record
  SME_REQUIRED; do not invent (MOI §4.8).

## 17. Completion-evidence requirements

Sequence: validate first, then finalise the completion report, then commit the completion
report as a second commit. The completion report must contain the implementation commit
hash but must NOT attempt to contain its own completion-report commit hash (inserting that
hash would change the hash). The completion-report hash is reported externally in the final
implementation response.

COMPLETION_REPORT.md (docs/issues/P1-001/) must contain:
- Issue ID, summary, files created (exact list matching §5).
- Commands executed + EXACT results (§11), distinguishing passed/failed/skipped/
  not-available/blocked-by-environment/blocked-by-human-authority (MOI §6 Step 5).
  Never "tests should pass."
- Contracts changed: none. Migrations: none. Determinism impact: none.
- Security/privacy review: per §13. Known limitations: no buildable artifact (by design).
- Unresolved decisions: OWNER_REQUIRED items listed.
- Rollback: per §15. Recommended next issue: P1-002.
- Product Owner approval line for Sprint-1-gate bullet 1.

## 18. Human-review-debt classification

- P1-001 is LOW-risk governance/documentation.
- It does NOT fall into any MOI §6 high-risk category.
- No human technical reviewer required to pass P1-001.
- Product Owner approval is required (scope/commercial authority), NOT technical code review.
- Release state: SCAFFOLDED. Not AI_IMPLEMENTED_PENDING_HUMAN_REVIEW.
- HUMAN_REVIEW_DEBT entry: none required.

## 19. Explicit exclusions deferred to P1-002 through P1-010

- P1-002: pin toolchains + lockfiles.
- P1-003: reproducible bootstrap/preflight commands.
- P1-004: canonical identifiers/units/tolerance profile (Rust).
- P1-005: Rust workspace + crate boundaries.
- P1-006: FastAPI skeleton + error contract.
- P1-007: PostgreSQL 18 schema + tenant RLS baseline (first migration + RLS negative test).
- P1-008: React workspace shell + command registry.
- P1-009: Tauri desktop shell + secure native bridge.
- P1-010: CI foundation + contract gates (.github/workflows + Docker/Compose).

P1-001 produces ONLY the governance/ownership/template/provenance scaffold the above obey.