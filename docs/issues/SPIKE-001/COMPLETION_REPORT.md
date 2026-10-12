# COMPLETION_REPORT — SPIKE-001

- **Issue:** SPIKE-001 — Garment-neutral drafting runtime and pleated-pants internal prototype
- **Implementer / reviewer:** Claude (Opus 5.5); self-review only (D-0002). Pattern SME review (SME-0009) and rights decision (R-0015) outstanding.
- **Release state:** `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW` — internal prototype, production-blocked.

## Delivered
- `crates/draft` (`pattern_draft`): bounded draft language (parser, single-assignment statements, dimension-checked expressions), nine point constructions, line/curve outline edges (cubic Béziers through points with tangent constraints), internal lines, darts (width `SME_REQUIRED`), notches, explicit grain policy, outline measures; CGDM integrity + validation; geometry report `pattern-draft-report/0.1`. Tolerances from the named ToleranceProfile; only `+ − × ÷ sqrt`.
- `pattern-kernel draft <draft> <inputs> --out <pattx> [--report] [--svg]`: writes a package that is re-opened through the secure reader before it is returned; 1:1 SVG with a 100 mm scale bar.
- `fixtures/drafts/zarapkar_pleated_pants/`: the method as a draft (36 points, front + back), the book's worked-example inputs, README with 15 interpretations for the SME and the not-encoded list, byte-exact goldens (package, report, SVG).
- Web demo: second project "Pleated pants — internal prototype draft" shows the kernel's projection of the draft (`fixtures/view/zarapkar_prototype_display_list.json`).
- `make golden`: CLI suite checks the draft outputs byte-for-byte; 8 new adversarial draft cases (37/37 refused safely).
- Docs: `docs/drafting/DRAFT_LANGUAGE.md`; ADR-0001 amendment; D-0020, R-0015, SME-0009, A-0009, human-review debt row.

## CI evidence
- GitHub Actions CI run 38204999985 on commit 17c5551: all jobs passed, incl. Rust kernel on ubuntu/windows/macos (prototype goldens byte-identical across platforms), `make golden` suite, Python + contracts, PostgreSQL integration, web, desktop shell ×3. Images and private-edition drill run 38204999969: passed.

## Evidence (local, cloud container, Rust 1.97.0 with --ignore-rust-version — A-0007)
- `cargo test --workspace`: 234 passed, 0 failed (incl. 12 language tests, 1 prototype test, 5 CLI draft tests, view projection golden).
- `cargo clippy --all-targets -D warnings`, `cargo fmt --check`: clean. Crate boundaries: PASS (18 crates).
- `run_golden.py --only fixtures.manifest,kernel.cli,kernel.adversarial`: PASSED.
- Web: 41 tests passed; `tsc --noEmit` clean. `ruff check tools/golden`: clean.
- Robustness: every measurement ±10 % singly and together, plus both parameter range ends (18 cases) — closed, non-self-intersecting pieces.
- Book example: front/back inseam 742.9/739.7 mm, side seam 1012.6/1011.5 mm (reported, not judged; limits are SME-0007).

## Not achieved / out of scope
- Pocket, fly, waistband, turn-ups, seam allowances, hem inturns; dart width (not in the source).
- Commercial use: blocked on R-0015. Production use: blocked on SME-0009 and the Phase 2 pack approval path.
- Contracts/OpenAPI check not run locally (no matching Python 3.13.15 environment); passed in CI.

## Recommended next step
Pattern SME drafts the same pleated pants on paper at 1:1 from the book example, overlays the printed `expected/preview.svg`, and answers the 15 questions in the fixture README.
