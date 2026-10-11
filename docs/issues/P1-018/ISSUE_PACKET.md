# ISSUE_PACKET — P1-018

1. **Objective** — `.pattx` v0.1 manifest and deterministic package writer with atomic save. Phase 1 / Sprint 2 / M1. **Risk: High** (`.pattx`).
2. **Controlling requirements** — Phase 1 ".pattx v0.1 Specification" (container layout, manifest required fields, writer rules: stable ordering, canonical JSON, checksums over exact entry bytes, sibling temp → validate → flush → atomic replace, no secrets/UI state); FND-060; Sprint 2 gate ".pattx writes deterministically … recovers atomically".
3. **Dependencies** — P1-011, P1-012 (and P1-014 for the saveable gate).
4. **Allowed paths** — `crates/pattx/**`, `Cargo.toml` (zip pin), `Cargo.lock`, docs/registers.
5. **Forbidden** — Hostile-input reader and migration (P1-019); E2E save/recovery (P1-020).
6. **Contracts** — Manifest `{format:"pattx", format_version:"0.1", schema_version, project_id, revision_id, tenant_id, created_at, generator{name,version}, restriction_labels, tolerance_profile, entries[{path, sha256, media_type, size_bytes}]}`; member layout per crate docs.
7. **Fixtures** — Synthetic project; cross-platform golden package digest.
8. **Approach** — Members built from typed structs as canonical JSON; manifest first, then members in path order; STORED entries, fixed DOS epoch timestamp, 0644 permissions; caller-supplied `created_at` (no clock); saveable validation gate before packaging; atomic write with verification callback and temp cleanup.
9. **Tests** — 7 (see report).
10. **Commands** — `cargo test -p pattern_pattx`, clippy, fmt, boundaries.
11. **Security/privacy** — No tokens/secrets/UI state are serialisable from the domain types; preview names restricted to a safe charset.
12. **Migration** — Defines v0.1.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
