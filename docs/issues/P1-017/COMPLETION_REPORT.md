# COMPLETION_REPORT — P1-017

- **Issue:** P1-017 — Implement undo, redo and recovery journal
- **Implementer / reviewer:** Claude (Opus 5.5) / self-review only. **High-risk → cross-model review required.**
- **Release state:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`

## Important finding (determinism)
The first replay test diverged at operation 60. Cause: `serde_json`'s default float parser is not guaranteed correctly rounded, so `0.19999999999999996` could re-parse 1 ULP off, making replayed geometry differ from the journaled state hash. Fixed by enabling `serde_json`'s `float_roundtrip` feature workspace-wide (also protects `.pattx` reopen "without drift", FND-150). Recorded as D-0011. The state-hash verification in recovery is what caught it.

## Commands executed and results
| Command | Result |
|---|---|
| `cargo test -p pattern_commands` | **Passed** — 13 unit + 8 integration |
| `PATTERN_REPLAY_N=10000 cargo test --release … fixed_seed` | **Passed** — 10 000 ops, journals byte-identical across runs, recovery reproduces state; golden `594b613f…6346` (4.0 s) |
| `cargo test --workspace --exclude pattern-cad-desktop` | **Passed** — 83 (domain 37, geometry 20, validation 5, commands 21) |
| `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` | **Passed** |
| `check_crate_boundaries.py` | **Passed** |

## Tests added
Undo/redo exact states for geometry and metadata, nothing-to-undo/redo, redo cleared by new command; diverged history refused; journaled 300-op session recovers exact state and undo depth; fixed-seed replay determinism (+ 10k golden in CI); torn final write ignored (49/50 replayed); corrupt line, tampered record, wrong base and garbage header rejected; journal fsync failure rolls back in-memory change; real file sink round trip.

## Known limitations
Cross-platform equality of the 10k golden is asserted only once CI runs on Windows/macOS/Linux (A-0006). Journal chain is tamper-evident, not authenticated (no key).

## Rollback
Revert commit.

## Recommended next issue
P1-018 — `.pattx` manifest and deterministic writer.
