# Decision Register

Records architecture, governance, and implementation decisions. Each decision
must cite the controlling authority under which it was made.

| ID | Date | Decision | Authority | Rationale | Supersedes | Status |
|---|---|---|---|---|---|---|
| D-0001 | 2026-08-11 | Adopt the MOI authority order as the repository governance hierarchy | MOI §2 | First governance decision; establishes the authority order for all subsequent work | — | Accepted |
| D-0002 | 2026-08-12 | Claude Code acts as primary implementer for P1-002 onward, in addition to its existing Independent Reviewer role, by explicit Product Owner instruction | Product Owner direct instruction | MOI §6/§7 requires cross-model review for high-risk work; low-risk issues (toolchain, docs, config) may proceed with Claude Code self-review, but this creates a self-review gap the Product Owner should be aware of for any future high-risk issue (geometry, `.pattx`, tenant/RLS, auth, AI tool interfaces, migrations) | — | Accepted |
| D-0003 | 2026-08-12 | P1-002 root manifests (`Cargo.toml`, `package.json`) point only at a placeholder `tools/toolchain_probe/{rust,node,python}` package, not at real `crates/`/`apps/`/`services/`/`packages/` skeletons | Phase 1 pack "Mandatory initial sequence" step 3 vs. P1-001's forbidden-paths list (crates/apps/services/packages skeletons reserved for P1-004/005/006/007/008/009) | Real lockfiles cannot be generated from empty workspaces; the probe package resolves the tension without pre-empting later, dependency-owning issues | — | Accepted |
| D-0004 | 2026-10-11 | Product Owner instruction 'build it based on the files in the folder' accepted as approval to proceed through Sprint 1 and Sprint 2 (P1-004 → P1-020) in dependency order, one commit set per issue, on branch phase-1 | Product Owner direct instruction (2026-10-11) | MOI §14 asks for approval before implementing; the instruction gives it for the backlog in order. Each issue still gets its own packet, report and commit | — | Accepted |
| D-0005 | 2026-10-11 | Built-in tolerance profile SYNTHETIC_DEV v1 holds numerical-robustness values only (1 µm coincidence/closure, 10 µm min segment, 1e-9 parameter/angle eps, 100 m coordinate budget); authority enum distinguishes engineering defaults from Pattern-SME-approved profiles | FND-040, MOI §4.2/§4.8 | Geometry needs explicit comparison tolerances now; garment construction tolerances remain SME_REQUIRED (SME-0001) | — | Accepted |
| D-0006 | 2026-10-11 | Kernel crate boundaries per ADR-0001; toolchain_probe Rust crate removed as superseded | FND-010, D-0003 | Real crates now exist to lock against | — | Accepted |
| D-0007 | 2026-10-11 | Python services share one uv workspace (root pyproject.toml + uv.lock); OpenAPI committed as JSON; P1-002 Python probe removed | FND-020, FND-080, D-0003 | One lock for all services; JSON avoids a YAML dependency | — | Accepted |
| D-0008 | 2026-10-11 | Web shell uses a minimal in-house typed router instead of a router dependency; command registry is a separate workspace package consumed by web and desktop | FND-010 (packages/command_registry), Phase 1 dependency-churn guidance | Fewer pinned dependencies; one command source for every host | — | Accepted |
| D-0009 | 2026-10-11 | Tauri crate pinned to the 2.11 line matching CLI 2.11.4/API 2.11.1, with transitive tauri-* crates pinned via Cargo.lock; desktop crate excluded from Cargo default-members | Phase 1 frozen toolchain baseline | tauri 2.11.4 does not compile against tauri-runtime 2.12; kernel crates must build without GUI libraries | — | Accepted |
| D-0010 | 2026-10-11 | Pack P1-003 scope 'reproducible bootstrap and preflight commands' (not covered by the earlier P1-003 CI-skeleton commit) is delivered within P1-010 via Makefile + tools/bootstrap/bootstrap.py | Phase 1 ordered issue index; FND-020 | Avoids renumbering committed history; the gap is closed before Sprint 1 gate | — | Accepted |
| D-0011 | 2026-10-11 | serde_json pinned with the float_roundtrip feature workspace-wide; sha2 =0.11.0 allowed in pattern_commands | MOI §4.4 determinism; FND-050 replay; FND-150 reopen without drift | Default float parsing can be 1 ULP off and broke journal replay (found by state-hash verification in P1-017) | — | Accepted |
| D-0012 | 2026-10-11 | .pattx writer stores entries uncompressed (STORED); zip =9.0.1 with deflate (zlib-rs) only for reading third-party packages | Phase 1 .pattx writer 'stable … checksums cover exact entry bytes'; MOI §4.4 | Byte stability must not depend on compressor versions or CPU-specific paths | — | Accepted |
| D-0013 | 2026-10-11 | Candidate role→action matrix (contracts/authz/role-action-matrix.json): approve/production-release/fit-case promotion are Pattern-SME-only; tenant_admin manages members but cannot approve patterns | M4-020, MOI §4.5 | Needed to enforce authorization now; final grants need Product Owner + security review | — | Proposed |
| D-0014 | 2026-10-11 | One viewport camera, defined in Rust (pattern_view); the web canvas uses a TypeScript mirror of the affine camera only, verified step-by-step against fixtures/view/viewport_golden.json. Flattening, picking, snapping and all CGDM computation stay in Rust; the browser shows a Rust-generated projection fixture until a WASM build exists. 100 % zoom = physical size at 96 CSS px/inch; navigation range 1 %–6400 % (UI policy, not a tailoring value) | FND-090, M1-E1, ADR-0001 | Per-frame IPC for camera moves would make pan/zoom latency depend on the bridge; a golden-checked mirror keeps one definition without a TypeScript geometry engine | — | Proposed |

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