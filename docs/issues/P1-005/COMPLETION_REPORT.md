# COMPLETION_REPORT — P1-005

- **Issue:** P1-005 — Create Rust workspace and crate boundaries
- **Implementer / reviewer:** Claude (Opus 5.5) / self-review (D-0002)
- **Release state:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`

## Summary
Nine kernel crates exist (`pattern_domain` + eight skeletons). Allowed dependency graph and third-party allowlists are declared in `tools/conformance/crate_boundaries.toml` and enforced by `check_crate_boundaries.py`, which also rejects unlabelled epsilon literals. The P1-002 Rust toolchain-probe crate is removed (superseded, D-0003). ADR-0001 records the decision.

## Files changed
`Cargo.toml`, `Cargo.lock`, `crates/{geometry,validation,commands,pattx,pattern_recipes,alterations,interchange,marker}/{Cargo.toml,src/lib.rs}`, `crates/domain/{Cargo.toml,src/units.rs}` (lint opt-in, test allow), `tools/conformance/{crate_boundaries.toml,check_crate_boundaries.py,test_check_crate_boundaries.py}`, `docs/adr/{README.md,ADR-0001-rust-crate-boundaries.md}`, deleted `tools/toolchain_probe/rust/**`.

## Commands executed and results
| Command | Result |
|---|---|
| `cargo build --workspace --locked` | **Passed** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **Passed** |
| `cargo fmt --all --check` | **Passed** |
| `cargo test --workspace` | **Passed** — 15 passed (domain), skeletons 0 tests |
| `python3 tools/conformance/check_crate_boundaries.py` | **Passed** — 9 crates |
| `python3 -m unittest discover -s tools/conformance -v` | **Passed** — 4 tests |

Toolchain note A-0007 applies (rustc 1.97.0, `--ignore-rust-version`).

## Security/privacy · Determinism
Kernel cannot depend on `rand`, async, network or DB crates — protects deterministic offline execution.

## Known limitations
Epsilon scan is lexical. `cargo-deny` licence scanning deferred to P1-010/P1-055.

## Rollback
Revert commit.

## Recommended next issue
P1-006 (FastAPI skeleton), independent of P1-005.
