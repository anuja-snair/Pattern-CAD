# ADR-0001: Rust kernel crate boundaries and naming

## Status

Proposed (AI-authored; awaiting human technical review — no human architect exists yet, MOI §9)

## Context

FND-010 and the Phase 1 monorepo shape require `crates/{domain,geometry,commands,pattx,validation,pattern_recipes,alterations,interchange,marker}`. M1-001 forbids hidden module-specific unit/tolerance systems and any non-Rust production geometry. Boundaries must be machine-checked, not just documented.

## Decision

1. Directory names follow the spec; package names are prefixed `pattern_` (`pattern_domain`, `pattern_geometry`, …) to avoid collisions with public crates.io names.
2. Allowed dependency direction: `domain ← geometry ← validation ← commands ← pattern_recipes ← alterations`; `pattx → {domain, validation}`; `interchange → {domain, geometry, validation}`; `marker → {domain, geometry}`.
3. Each crate has an explicit third-party allowlist. Async runtimes, network, database, WASM-bindgen, Tauri and `rand` are globally forbidden in kernel crates (determinism and offline execution).
4. `tools/conformance/check_crate_boundaries.py` enforces (2)–(3) from `cargo metadata` and also rejects unlabelled epsilon literals outside `crates/domain/src/tolerance.rs`.
5. `unsafe_code = "forbid"` workspace-wide.
6. `grading` and `wasm_bridge` (FND-010) are added by their owning later-phase issues.

## Amendment (P1-020, 2026-10-11)

Added `pattern_workspace` (`crates/workspace`): local document lifecycle composing `pattern_commands` and `pattern_pattx` (open, journaled session, atomic save of new revisions, crash recovery). Allowed: `pattern_domain`, `pattern_commands`, `pattern_pattx`, `thiserror`. `pattern_commands` may use `sha2` (journal chain, P1-017); `pattern_pattx` uses `zip` with only the zlib-rs deflate backend (D-0012).

## Amendment (Sprint 3, 2026-10-11)

Module 2 code lives in `pattern_mtm` (`crates/mtm`: measurement registry, BodyProfile, StyleSpec, block catalogue, POM service), `pattern_recipes` (DSL), `pattern_alterations` (rule ordering) and `pattern_generation` (`crates/generation`: plan validation, compile, deterministic execution, report). Allowed edges are in `crate_boundaries.toml`.

## Amendment (Sprint 4, 2026-10-11)

Added `pattern_cli` (`crates/cli`, binary `pattern-kernel`): the headless kernel tool services call so the SaaS control plane never parses geometry itself (M4-070). It opens packages with the same hostile-input reader as the desktop (`verify`) and writes re-identified synthetic packages for tests (`synthetic-package`). Allowed: `pattern_domain`, `pattern_validation`, `pattern_pattx`, `pattern_mtm`, `serde`, `serde_json`. No network, database or async runtime. P1-040 adds the `pattern_generation` edge so `validate-plan-synthetic` can run Module 2 plan validation independently of the AI service (M3-140 'Module 2 independently validates every executable plan').

## Amendment (Sprint 5, 2026-10-11)

Added `pattern_view` (`crates/view`): viewport camera and transient display/pick projections for the CAD canvas (P1-041..P1-043). Allowed: `pattern_domain`, `pattern_geometry`, `pattern_validation`, `serde`, `serde_json`, `thiserror`; `pattern_mtm` for tests only. Projections are never persisted and never mutate CGDM. Added `pattern_editor` (`crates/editor`): the interactive editor session (selection mode, selection, tool state machines) over `pattern_commands`; allowed `pattern_domain`, `pattern_geometry`, `pattern_commands`, `pattern_view`, `pattern_validation`, `serde`, `thiserror`. Only an accepted tool step produces a `DomainCommand`. `pattern_interchange` gains `serde`, `serde_json`, `thiserror` and `sha2` (export checksums) for the DXF parser, inspector and export (P1-048..P1-050); `pattern_cli` may depend on it.

## Amendment (Sprint 6, 2026-10-11)

Added `pattern_sync` (`crates/sync`): desktop offline cache (content-addressed `.pattx` objects) and durable sync queue (P1-053). Allowed: `pattern_domain`, `pattern_pattx`, `serde`, `serde_json`, `thiserror`, `sha2`. It performs no network I/O; hosts (desktop UI, `pattern-kernel sync`) do HTTP and report outcomes. `pattern_cli` may depend on it. `pattern_generation` gains a production-candidate report module (P1-051) using existing edges.

## Amendment (SPIKE-001, 2026-10-12)

Added `pattern_draft` (`crates/draft`): the garment-neutral drafting runtime (draft language, dimension-checked expressions, point constructions, curves through points → CGDM pieces; D-0020). Allowed: `pattern_domain`, `pattern_geometry`, `pattern_validation`, `serde`, `serde_json`, `thiserror`. It contains no garment vocabulary or tailoring values; drafts are data. `pattern_cli` may depend on it (`pattern-kernel draft`). To be reconciled with the Phase 2 v2 expression/recipe crates (P2V2-021..026).

## Amendment (SPIKE-002, 2026-10-12)

`pattern_geometry` gains `offset` (curve offsets, derived cutting line, polygon self-intersection; ADR-0003). `pattern_cli` may depend on `pattern_geometry` (SVG cutting line and marks). `pattern_view` projects the derived cutting line. No new external crates.

## Consequences

Adding a dependency to a kernel crate is a reviewed change to `crate_boundaries.toml`. Geometry cannot accidentally gain I/O. The epsilon scan is lexical, so it can be bypassed by constants computed at runtime; reviewers still check tolerance use.

## Alternatives considered

- `cargo-deny` bans only: covers third-party crates but not internal direction; may be added later for licence scanning.
- A single monolithic crate: rejected — loses enforceable boundaries.

## References

- Controlling specification: FND-010, FND-040, FND-090, M1-001, Phase 1 "Exact Repository Bootstrap"
- Related issues: P1-005
