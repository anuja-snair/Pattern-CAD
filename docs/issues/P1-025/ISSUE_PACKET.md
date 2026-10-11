# ISSUE_PACKET — P1-025

1. **Objective** — A small, typed, reviewable recipe language with a bounded lexer/parser, static unit checking and a deterministic evaluator. Phase 1 / Sprint 3 / M2. **Risk: High** (safe evaluation).
2. **Controlling requirements** — M2-050 (typed recipe; arithmetic with explicit units; allowlisted operations; no arbitrary code, network, filesystem or model-generated expressions; compiled and executed through Module 1 commands); MOI §4.3 (AI may not produce formulas); Phase 1 'Mock recipe containing only fixed, allowlisted test moves'.
3. **Dependencies** — P1-024.
4. **Allowed paths** — `crates/pattern_recipes/**`, `tools/conformance/crate_boundaries.toml` (allow `pattern_mtm`), docs/registers.
5. **Forbidden changes** — No other operations than `move`; no recipe content with tailoring meaning; no compilation to commands (P1-026).
6. **Contracts and schemas** — Grammar documented in `crates/pattern_recipes/src/lib.rs`. Units: length (`mm`) and scalar; length×length and scalar÷length rejected; deltas must be lengths.
7. **Fixtures** — Inline synthetic recipes in tests; the mock trouser recipe arrives with P1-026/P1-029.
8. **Implementation approach** — Line-oriented recursive descent; names resolve only to earlier `input`/`let` (no forward references, no shadowing); each anchor moved at most once per recipe; budgets: 64 KiB source, 20 000 tokens, nesting 32, 512 statements, identifiers ≤ 64 chars, |numbers| ≤ 10⁶; evaluation checks division by zero, non-finite results and asserts.
9. **Tests** — 8 integration tests.
10. **Commands that must pass** — `cargo test -p pattern_recipes`, clippy, fmt, boundaries.
11. **Security/privacy impact** — Recipes are untrusted text: no I/O, calls or code execution exist in the language (10 hostile inputs rejected).
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Any real recipe content is SME_REQUIRED (existing gate-zero).
15. **Required completion evidence** — COMPLETION_REPORT.md.
