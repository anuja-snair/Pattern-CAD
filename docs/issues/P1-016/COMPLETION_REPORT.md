# COMPLETION_REPORT — P1-016

- **Issue:** P1-016 — Implement move-anchor command with remapping contract
- **Implementer / reviewer:** Claude (Opus 5.5) / self-review only. **High-risk → cross-model review required.**
- **Release state:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`

## Commands executed and results
| Command | Result |
|---|---|
| `cargo test -p pattern_commands` | **Passed** — 13 (6 new) |
| `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` | **Passed** |

## Tests added
Absolute move: anchor and both attached segment ends coincide with target; event lists anchor + 2 segments; no invalidated anchors; notch on adjacent side reported as reparameterised; no findings. Control policy: `keep` leaves controls, `translate_adjacent` moves only the adjacent control. Self-intersecting edit accepted with `M1.LOOP.SELF_INTERSECTION` finding. Out-of-budget target and unknown anchor rejected with project unchanged. Named point (no segments) moves. Identical command → identical bytes.

## Remapping contract
Documented in `crates/commands/src/engine.rs` module docs: topology-preserving commands keep all IDs; parameter-attached features keep `t`; future topology-changing commands must list invalidated anchors and remap or reject dependants.

## Rollback
Revert commit.

## Recommended next issue
P1-017 — undo, redo and recovery journal.
