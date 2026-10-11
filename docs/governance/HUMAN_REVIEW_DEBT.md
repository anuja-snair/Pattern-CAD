# Human Review Debt

Per MOI §9, every AI-implemented item that requires human review is recorded here.
Human-review debt does not necessarily block synthetic development. It DOES block
production claims where the missing review concerns pattern accuracy, fit, DXF
factory compatibility, security, privacy, financial settlement, destructive
migrations, or production release.

| Issue | Component | Risk | AI Implementer | AI Reviewer | Automated Evidence | Required Human Reviewer | Reason | Blocks Pilot | Blocks Production | Blocks GA |
|---|---|---|---|---|---|---|---|---|---|---|
| P1-004 | pattern_domain ids/units/tolerance | Medium | Claude Opus 5.5 | Self-review (D-0002) | 15 unit tests, clippy -D warnings | Rust technical reviewer | Core value types every crate depends on | No | Yes | Yes |
| P1-006 | pattern_api error contract & tenant context | Medium | Claude Opus 5.5 | Self-review (D-0002) | 15 pytest, ruff, mypy strict | Security reviewer | Dev-header identity mode must never reach production; tenant context is a security boundary | No | Yes | Yes |
| P1-007 | PostgreSQL schema, RLS, immutability triggers, migration runner | High | Claude Opus 5.5 | Self-review only (cross-model review pending) | 15 two-tenant DB tests on PG16 | Security reviewer + DBA | Tenant isolation and destructive-migration policy are security boundaries (MOI §7 high-risk) | Yes | Yes | Yes |
| P1-009 | Tauri native bridge, capability and CSP | High | Claude Opus 5.5 | Self-review only | 5 bridge tests, release build | Security reviewer | Native IPC surface between web content and local machine | Yes | Yes | Yes |
| P1-013 | pattern_geometry curve primitives | High | Claude Opus 5.5 | Self-review only (cross-model review pending) | 12 property-style tests | Computational-geometry reviewer | Geometry is a high-risk category (MOI §6 step 6) | No | Yes | Yes |
| P1-014 | Loop validation + validation report levels | High | Claude Opus 5.5 | Self-review only | 13 tests incl. adversarial loops | Computational-geometry reviewer; Pattern SME for level semantics | Gatekeeps reviewable/production_candidate states | No | Yes | Yes |
| P1-015/016/017 | Command engine, move-anchor, history, journal, recovery | High | Claude Opus 5.5 | Self-review only | 21 command tests + 10k-op replay golden | Rust technical reviewer | Command transactions and recovery are high-risk (MOI §6) | No | Yes | Yes |
| P1-018/019 | .pattx writer and hostile-input reader | High | Claude Opus 5.5 | Self-review only | 19 tests incl. 20+ hostile package variants; golden digest | Security reviewer (parser), Rust reviewer | Secure parsing of untrusted files is a security boundary; .pattx is canonical | Yes | Yes | Yes |
| P1-020 | Workspace save/recovery lifecycle | High | Claude Opus 5.5 | Self-review only | 8 file-level E2E crash tests | Rust reviewer; desktop/release lead | Data-loss risk on crash paths | Yes | Yes | Yes |
| P1-025/026/027 | Recipe DSL, compiler, alteration precedence | High | Claude Opus 5.5 | Self-review only | 23 tests incl. hostile DSL inputs and supported-range corners | Rust reviewer; Pattern SME (semantics) | Safe expression evaluation and rule precedence are high-risk (MOI §6) | No | Yes | Yes |
| P1-028/029/030 | POM service, fixture set, generation pipeline | High | Claude Opus 5.5 | Self-review only | POM hand-checks, 13 byte-exact fixtures, 6 slice tests | Rust reviewer; Pattern SME (pipeline semantics) | Generation pipeline is the AI/geometry boundary | No | Yes | Yes |
| P1-031 | OIDC token validation, membership-scoped tenant context, PKCE | Critical | Claude Opus 5.5 | Self-review only | 26 tests incl. 15 invalid-token cases | Security reviewer | Authentication is the primary security boundary (MOI §7 high-risk) | Yes | Yes | Yes |
| P1-032 | Role/action authorization matrix | High | Claude Opus 5.5 | Self-review only | 143 tests | Security reviewer + Product Owner | Authorization grants are a policy decision | Yes | Yes | Yes |
| P1-033 | Project API and approval workflow | Critical | Claude Opus 5.5 | Self-review only | 7 DB integration tests incl. SoD, idempotency, synthetic block | Security reviewer; Pattern SME (workflow semantics) | Approval forgery/bypass must be impossible (M4-170) | Yes | Yes | Yes |
| P1-034 | Content-addressed artifact storage + kernel-verified upload/download | High | Claude Opus 5.5 | Self-review only | 8 tests (store unit + DB integration: verify, idempotent replay, immutability conflict, identity mismatch, tamper, size cap, two-tenant isolation) + 3 Rust CLI tests | Security reviewer; platform/storage reviewer | Untrusted uploads, object storage and tenant isolation; filesystem store only (no SSE/lifecycle/legal hold yet) | Yes | Yes | Yes |
| P1-035 | Desktop revision sync, branch heads and resolution (server side) | High | Claude Opus 5.5 | Self-review only | 5 DB integration tests (cursor sync, replay, divergent branch + resolution, parent mismatch, two tenants, role revocation, rejected head) | Security reviewer; Pattern SME (branch/merge semantics); desktop lead | Sync must lose no work and never merge geometry server-side | Yes | Yes | Yes |
| P1-036 | AI provider gateway + deterministic mock | High | Claude Opus 5.5 | Self-review only | 8 unit tests (determinism, redaction, strict parse, bounded repair, fallback, tenant policy, cost limit, template immutability) | Security/privacy reviewer; AI/retrieval lead | Provider calls carry customer data; policy/consent/redaction are privacy controls | Yes | Yes | Yes |
| P1-037 | Text measurement and style intake | High | Claude Opus 5.5 | Self-review only | 10 unit tests (contract-valid unconfirmed drafts, unit conversion, missing→one question, contradiction, non-body, implausible, hallucination/unknown rejected, long input, style) | Pattern SME (SME-0005); privacy reviewer | Body measurements are sensitive personal data; intake errors propagate into patterns | Yes | Yes | Yes |
| P1-038 | Rights-filtered catalogue retrieval | High | Claude Opus 5.5 | Self-review only | 6 tests incl. 5 two-tenant PostgreSQL tests proving filtered rows never reach ranking | Security reviewer; rights/legal owner; AI/retrieval lead | Cross-tenant or unlicensed retrieval is a release blocker (M3-140) | Yes | Yes | Yes |
| P1-039 | Schema-constrained pattern planner + output firewall | Critical | Claude Opus 5.5 | Self-review only | 18 tests incl. 12 adversarial plan outputs (fabricated IDs, foreign recipe, coordinates, formulas, code, undeclared/over-limit parameters, production_ready, other tenant) | Security reviewer; Pattern SME (rule-input semantics); AI/retrieval lead | MOI: AI never emits coordinates/formulas or unapproved IDs | Yes | Yes | Yes |
| P1-040 | AI evaluation + adversarial suite (extraction, retrieval, planning, Module 2 acceptance) | High | Claude Opus 5.5 | Self-review only | 9 eval tests + 1 redaction regression + 1 Rust plan-check test; enforced safety gates pass on the mock baseline; JSON report uploaded by CI | Pattern SME (accuracy thresholds, real labelled intake set — SME-0005); security reviewer (adversarial coverage) | Release gate for M3; mock numbers are a pipeline baseline, not model evidence | Yes | Yes | Yes |
| P1-041 | Viewport camera + display projection (Rust pattern_view, web canvas, desktop view_display_list) | Medium | Claude Opus 5.5 | Self-review only | 6 camera unit + 3 golden tests (Rust); 4 camera-mirror + 4 canvas tests (web); 1 desktop kernel test | Rust technical reviewer; UX reviewer (navigation, high-DPI, keyboard) | Canvas is the primary CAD surface; camera mirror must stay equal to Rust (golden-checked) | No | Yes | Yes |
| P1-042 | Picking, snapping (endpoint/semantic/midpoint/nearest/grid) and inspector projection; web selection + inspector | Medium | Claude Opus 5.5 | Self-review only | 5 Rust pick/snap/inspector tests; desktop selection test; web workspace tests | Rust technical reviewer; UX reviewer | Selection is the entry to every edit; snap priority order is a UX policy (recorded in code docs) | No | Yes | Yes |
| P1-043 | Move-anchor interactive tool session (pattern_editor) + desktop IPC + prompt rail | High | Claude Opus 5.5 | Self-review only | 6 editor tests incl. 100/400/1600 % zoom, refusal, cancel, undo/redo; 3 desktop kernel tests; web workflow test | Rust technical reviewer; Pattern SME (default control-point policy TranslateAdjacent); UX reviewer | First interactive geometry edit; default curve-handle behaviour affects pattern shape | No | Yes | Yes |
| P1-044 | Measurement intake + confirmation screen; API intake/registries/body-profile confirmation | High | Claude Opus 5.5 | Self-review only | API: intake, AI-disabled fallback, server-stamped confirmation, audit without values, role and tenant checks; web: Confirmed/Inferred/Required flow, demo/forbidden states | Pattern SME (wording body vs garment vs ease — SME-0005); privacy reviewer (sensitive body data) | Body measurements are sensitive and drive the pattern | Yes | Yes | Yes |
| P1-045 | Trouser style specification screen; API style intake/confirmation | Medium | Claude Opus 5.5 | Self-review only | API: style intake/confirm with option validation; web: accept/reject/choose flow | Pattern SME (attribute set and labels) | Style choices select blocks/rules | No | Yes | Yes |
| P1-046 | Retrieval and generation-plan review screen; API plan proposal with evidence and Module 2 check | High | Claude Opus 5.5 | Self-review only | API: confirmed-inputs gate, evidence, injection warning, Module 2 acceptance via kernel CLI, tenant/role checks; web: evidence/warnings/Module 2 states | Pattern SME; security reviewer (AI boundary) | Plan review is where AI output meets the domain | Yes | Yes | Yes |
| P1-047 | Pattern SME validation and approval screen | Critical | Claude Opus 5.5 | Self-review only | web: synthetic release never offered, checksum confirmation, reject reason, stable idempotency key on retry, SoD refusal shown; server rules from P1-033 | Security reviewer; Pattern SME | Approval UI must not suggest a bypass; server remains authority | Yes | Yes | Yes |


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