# Risk Register

Records identified risks, their classification, and mitigation status.

| ID | Risk | Class | Likelihood | Impact | Mitigation | Owner | Status |
|---|---|---|---|---|---|---|---|
| R-0001 | No product source tree exists; repository is empty except for governance scaffold | Structural | Certain | High | Resolved by Phase 1 Sprint 1 (P1-001 creates governance; P1-002–P1-010 build the foundation) | M5 | Open (mitigated by Phase 1 execution) |
| R-0002 | No lockfiles or frozen toolchain evidence exist | Reproducibility | Certain | High | P1-002 pins toolchains and generates all three lockfiles | M5 | Open (P1-002) |
| R-0003 | No Pattern Master / human technical team | Authority | Certain | Critical | Standing constraint (MOI §9); all high-risk work caps at AI_IMPLEMENTED_PENDING_HUMAN_REVIEW; does not block synthetic Phase 1 work | Product Owner | Open (ongoing) |
| R-0004 | Gate zero not passed — no SME-approved trouser block, ease, POM, formulas, fit evidence, or commercial rights | Authority | Certain | Critical | Does not block Phase 1 synthetic work; blocks Phase 2 production-rule development; tracked as SME_REQUIRED | Product Owner / Pattern SME | Open (Gate zero) |
| R-0005 | Gerber 14.2 / Optitex 2022 round-trip testing is a future external-environment requirement | External | Certain | High | Documented as FUTURE requirement; not described as completed evidence; no DXF compatibility claims made without testing | M1 | Open (future) |
| R-0006 | Tenant-isolation design is AI-authored and only self-reviewed | Security | Possible | Critical | Composite tenant FKs, forced RLS, fail-closed context, 15 negative tests; human security review required before pilot | Product Owner (appoint reviewer) | Open |
| R-0007 | Desktop bundle identifier, code-signing identities and notarisation account not decided | Release | Certain | Medium | Placeholder identifier; bundling disabled until OWNER_REQUIRED decision (P1-056/057) | Product Owner | Open |
| R-0008 | CI actions pinned by major tag, not commit SHA (supply-chain) | Security | Possible | Medium | Pin to SHAs with Dependabot in P1-055 release hardening | M5 | Open |
| R-0009 | Identity provider not chosen (Keycloak/Entra/Auth0/…); client registrations and MFA policy undefined | Security | Certain | High | API validates any standards-compliant OIDC IdP; OWNER_REQUIRED decision before pilot | Product Owner | Open |
| R-0010 | No production AI provider selected (DeepSeek/Qwen/GLM/other); region, retention and data-processing terms undefined | Privacy | Certain | High | Gateway is provider-neutral; only the deterministic mock exists; tenant policy defaults to no-retention, local region; AI is optional and deterministic CAD works without it | Product Owner + privacy/legal | Open |
| R-0011 | No real Gerber 14.2 / Optitex 2022 sample exports, settings or customer DXF workflows are available; vendor DXF compatibility cannot be specified or tested (Phase 1 'DXF validation'; M1-054 piece-name regression on real files) | Interoperability | Certain | High | Only the documented PCAD-NEUTRAL profile ships; no compatibility is claimed; inspector refuses to guess units/grouping/layers; synthetic round trip passes with names preserved | M5 lab + Product Owner (obtain samples and signed loss classifications) | Open |
| R-0012 | No SaaS environment (managed PostgreSQL/object storage, owner, runbooks) exists, so the SaaS backup/restore drill required by Sprint 6 cannot be run | Operational | Certain | High | Private-edition drill runs the same migrations, schema and object layout end to end on every relevant change; SaaS drill is a release-evidence item before any SaaS pilot | M5 platform owner | Open |
| R-0013 | No code-signing material exists: no Windows code-signing certificate/signing service, no Apple Developer ID certificate or notarisation credentials, and no named owner for them, so signed Windows and signed/notarised macOS pilot artifacts (Sprint 6 exit) cannot be produced | Release | Certain | High | Pipelines build, install and self-check UNSIGNED verification artifacts on every desktop change and refuse to label them pilot; tagged/require_signed runs fail closed until material is configured as secrets | Product Owner + M5 release owner (procure certificates, choose signing provider, configure secrets) | Open |
| R-0014 | Two unexplained, non-reproducing DB-test failures: services/api test_assistant once locally (P1-051) and services/ai-orchestrator tests once in CI run 38165010606; 15 and 12 clean reruns respectively. A flaky gate can hide a real defect or erode trust in red builds | Quality | Possible | Medium | CI now surfaces FAILED/assertion lines as annotations so the next occurrence is diagnosable; do not retry-until-green. Recurred 2026-10-12: one local full run (test_assistant plan test) and CI run 38228032105 'make golden' (two attempts, log unavailable); golden failures are now annotated per suite | QA reviewer | Open |
| R-0015 | Commercial-use rights are unconfirmed for the drafting method in 'Zarapkar System of Cutting' (© the authors; Navneet/Gala), encoded as the internal prototype draft (formulas only — no text, diagrams or scans committed), and for the supplied 'Patternmaking for Fashion Design' copy (PDFDrive source; not used) | Legal/IP | Likely | High | Prototype is internal_prototype and production-blocked; the PDFs are not committed or ingested; owner obtains legal advice/licence or has the Pattern SME author rules (Phase 2 v2 §13: establish ownership/licences for blocks and books) before any customer use | Product Owner | Open |
| R-0016 | No real AI provider is configured: garment intake uses the deterministic mock (keyword choice, literal 'label number unit' reading) and image analysis is inactive, so prompt understanding for real customers is unproven | Product | Certain | High | Gateway is provider-neutral with schema/domain checks, redaction, consent and audit; owner chooses provider(s), region, zero-retention terms and cost limits; then run the AI evaluation suite with SME-agreed thresholds before customer use | Product Owner | Open |

## Schema

| Column | Description |
|---|---|
| ID | Unique risk identifier (R-NNNNN) |
| Risk | Description of the risk |
| Class | Structural / Reproducibility / Authority / Security / Privacy / External / Operational |
| Likelihood | Certain / High / Medium / Low |
| Impact | Critical / High / Medium / Low |
| Mitigation | How the risk is being addressed |
| Owner | Module or role responsible |
| Status | Open / Mitigated / Closed / Accepted |