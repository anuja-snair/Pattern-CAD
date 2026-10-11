# ISSUE_PACKET — P1-009

1. **Objective** — Tauri 2 desktop shell hosting the shared web UI, with a least-privilege, allowlisted native bridge to the Rust kernel. Phase 1 / Sprint 1 / M5. **Risk: High** (native bridge / installer surface).
2. **Controlling requirements** — FND-010 (`apps/desktop` reuses web packages); FND-090 (interactive geometry local in Rust core); Phase 1 frozen toolchain (Tauri CLI 2.11.4, API 2.11.1); M1-001 (no TypeScript geometry); Phase 1 security reviewer scope "native bridge".
3. **Dependencies** — P1-005, P1-008.
4. **Allowed paths** — `apps/desktop/**`, `apps/web/src/{main.tsx,nativeBridge.ts}`, `apps/web/package.json`, `Cargo.toml` (member + `default-members`), `Cargo.lock`, `pnpm-lock.yaml`, `.gitignore`, docs/registers.
5. **Forbidden** — Signing/notarisation/installers (P1-056/057); offline cache/sync (P1-053); wiring domain commands (P1-015+); shell/fs/http/process plugins.
6. **Contracts** — IPC `kernel_info() -> KernelInfo`, `dispatch_command(invocation) -> BridgeResponse | BridgeError{code,detail}`; Rust allowlist must equal TS `COMMAND_IDS` (unit-tested).
7. **Fixtures** — None.
8. **Approach** — `tauri-build` app manifest declares the two commands; `capabilities/main.json` grants only them; strict CSP; `withGlobalTauri=false`; `freezePrototype`; pure `bridge` module validates shape, ≤64 KiB size and allowlist; desktop crate excluded from `default-members` so kernel builds need no GUI libs.
9. **Tests** — allowlist equals TS registry; accept allowlisted; reject unknown/malformed (5 shapes); reject oversized; kernel info reports mm + profile.
10. **Commands** — `cargo test -p pattern-cad-desktop`, `cargo clippy -p pattern-cad-desktop --all-targets -D warnings`, `tauri build --no-bundle`, boundary check, web typecheck/tests.
11. **Security/privacy** — Bridge is an attack surface; recorded as SECURITY_REVIEW_REQUIRED debt.
12. **Migration** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Bundle identifier and signing identities are OWNER_REQUIRED (placeholder `dev.patterncad.desktop`, bundling disabled).
15. **Evidence** — COMPLETION_REPORT.md.
