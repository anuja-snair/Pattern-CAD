# ISSUE_PACKET — P1-019

1. **Objective** — Secure `.pattx` reader treating packages as hostile input, with migration dispatch by format/schema version. Phase 1 / Sprint 2 / M1. **Risk: High** (secure parsing).
2. **Controlling requirements** — Phase 1 ".pattx v0.1" Reader security (reject absolute paths, `..`, duplicate canonical paths, symlinks, encrypted entries, checksum/size mismatch, excessive entry count, compression ratio or uncompressed bytes; explicit resource budgets) and Migration (dispatch by version; migration creates a new revision; original preserved); FND-060; Sprint 2 gate ("opens securely"; "malicious packages fail with typed diagnostics").
3. **Dependencies** — P1-018.
4. **Allowed paths** — `crates/pattx/src/{reader.rs,lib.rs}`, `crates/pattx/tests/reader.rs`, docs/registers.
5. **Forbidden** — Migrations for non-existent versions; repairing packages.
6. **Contracts** — `ReadLimits` defaults: 256 MiB package, 4 096 entries, 64 MiB/entry, 256 MiB total, ratio 100, path ≤ 255. Typed `ReadError` variants.
7. **Fixtures** — Writer output from P1-018, mutated in tests into hostile variants.
8. **Approach** — Two-pass read: metadata pass (paths, case-folded duplicates, symlink, encryption, allowed locations, methods, declared sizes/ratios/total) then bounded decompression (`take(limit+1)`); manifest version dispatch before strict parse; exact manifest ⇄ entry set with size/SHA-256; strict entry schemas; reassembly; manifest/model ID, schema, restriction and tolerance cross-checks; saveable gate; non-blocking findings returned in the report.
9. **Tests** — 12 (see report).
10. **Commands** — `cargo test -p pattern_pattx`, clippy, fmt.
11. **Security/privacy** — Parser is a security boundary → SECURITY_REVIEW_REQUIRED debt; fuzzing deferred to the nightly suite (P1-059).
12. **Migration** — Dispatch framework only (v0.1 is the sole version).
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
