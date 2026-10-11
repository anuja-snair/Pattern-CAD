# ISSUE_PACKET — P1-056

1. **Objective** — Pipeline that builds the Tauri desktop app as a Windows x64 NSIS installer, signs it when signing material is configured, and verifies signature, silent install, headless kernel self-check and uninstall on a clean Windows runner. Phase 1 / Sprint 6 / M5. Risk: High.
2. **Controlling requirements** — Phase 1 'Release pipeline' (signed Windows installer, checksums), Sprint 6 exit 'Signed Windows and signed/notarised macOS pilot artifacts produced', MOI (never commit secrets; never claim evidence that does not exist).
3. **Dependencies** — P1-009 (desktop shell), P1-053 (offline cache/sync crate).
4. **Allowed paths** — `.github/workflows/desktop-pilot.yml`, `apps/desktop/src-tauri/{tauri.pilot.conf.json,icons/*,src/main.rs,src/lib.rs}`, docs/registers.
5. **Forbidden changes** — No certificate, key, password or signing-provider credential in the repository; no self-signed certificate presented as a pilot signature; dev config (`tauri.conf.json`, bundle inactive) unchanged.
6. **Contracts and schemas** — `desktop-self-check/0.1` (JSON written by `pattern-cad-desktop --self-check <file>`), `desktop-artifact-report/0.1` (mode, signature states, signer, install/uninstall and self-check result, commit).
7. **Fixtures** — Synthetic demo project bundled in the kernel (same as the dev shell).
8. **Implementation approach** — Pilot overlay config enables bundling (NSIS, per-user install mode, SHA-256 digest, full icon set incl. .icns/.ico generated from a 1024 px source with `tauri icon`). Signing goes through Tauri's `signCommand` taken from the repository variable `WINDOWS_SIGN_COMMAND`, with credentials only in secrets; this supports cloud-HSM/key-vault providers, which current CA/B rules require for code-signing keys. Without material the job builds an UNSIGNED verification artifact and proves it is NotSigned; on a `desktop-v*` tag or `require_signed` run it fails instead. Verification: Authenticode status of installer and installed exe, `/S` install, `--self-check` (display projection + DXF round trip), `/S` uninstall, SHA256SUMS.
9. **Tests** — Desktop unit test `self_check_passes_on_synthetic_demo`; the workflow job is the installer test.
10. **Commands that must pass** — `cargo clippy -p pattern-cad-desktop --all-targets -D warnings`; `cargo test -p pattern-cad-desktop`; local `tauri build --config src-tauri/tauri.pilot.conf.json --bundles deb` (config validation); GitHub `Desktop pilot installers` → `windows` job.
11. **Security/privacy impact** — Signing credentials are referenced only through secrets/variables; self-check output contains no body data. Unsigned artifacts are named `UNSIGNED-*`.
12. **Migration impact** — None.
13. **Rollback** — Revert commit; delete the workflow.
14. **Stop conditions** — STOP: a signed pilot installer needs a code-signing certificate held in a signing service, its provider choice and a named owner (R-0013). Until then only UNSIGNED verification builds exist and the Sprint 6 'signed Windows artifact' criterion is NOT met.
15. **Required completion evidence** — COMPLETION_REPORT.md; workflow run ID in RELEASE_EVIDENCE_REGISTER.md.
