# ISSUE_PACKET — P1-057

1. **Objective** — Pipeline that builds the desktop app as a universal (arm64 + x86_64) macOS .app and .dmg, signs with a Developer ID identity and notarises/staples when the material is configured, and verifies signature, Gatekeeper assessment, stapled ticket, architectures and the headless kernel self-check from the mounted DMG. Phase 1 / Sprint 6 / M5. Risk: High.
2. **Controlling requirements** — Phase 1 'Release pipeline' (signed/notarised macOS artifacts, checksums), Sprint 6 exit criterion, MOI (never commit secrets; no fabricated evidence).
3. **Dependencies** — P1-009, P1-053, P1-056 (shared self-check and pilot config).
4. **Allowed paths** — `.github/workflows/desktop-pilot.yml` (macos job), docs/registers.
5. **Forbidden changes** — No certificate, .p12, .p8 or Apple credential in the repository; ad-hoc signatures are never labelled as pilot artifacts.
6. **Contracts and schemas** — `desktop-self-check/0.1`, `desktop-artifact-report/0.1` (mode, architectures, Gatekeeper result, stapled flag, signer, commit).
7. **Fixtures** — Synthetic demo project bundled in the kernel.
8. **Implementation approach** — `tauri build --target universal-apple-darwin --bundles app,dmg` with the pilot overlay (hardened runtime). Signed mode exports only non-empty Apple variables to Tauri (certificate import, signing identity; notarisation through App Store Connect API key or Apple ID + app-specific password + team). Unsigned mode passes `signingIdentity: "-"` (ad-hoc, needed for the arm64 slice to run) and asserts Gatekeeper rejects it. Verification: DMG mount, `lipo -archs` universal, `codesign --verify --deep --strict`, `spctl --assess` + `stapler validate` (signed), `--self-check`, SHA256SUMS.
9. **Tests** — The workflow job is the test; desktop self-check unit test from P1-056.
10. **Commands that must pass** — GitHub `Desktop pilot installers` → `macos` job.
11. **Security/privacy impact** — Apple credentials only via secrets; the .p8 key is written to the runner temp directory only. Unsigned artifacts are named `UNSIGNED-*`.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — STOP: signed + notarised artifacts need an Apple Developer Program membership, a Developer ID Application certificate, notarisation credentials and a named owner (R-0013). Until then the Sprint 6 'signed/notarised macOS artifact' criterion is NOT met.
15. **Required completion evidence** — COMPLETION_REPORT.md; workflow run ID in RELEASE_EVIDENCE_REGISTER.md.
