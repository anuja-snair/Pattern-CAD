# ISSUE_PACKET — P1-055

1. **Objective** — Build the API and web images for linux/amd64 and linux/arm64 with SBOM and provenance attestations, as checksummed OCI archives. Phase 1 / Sprint 6 / M5. Risk: Medium.
2. **Controlling requirements** — Phase 1 'Release pipeline' (linux/amd64 and linux/arm64 images, checksums, SBOM and provenance), M5 release requirements (immutable digests, SBOM, signed provenance).
3. **Dependencies** — P1-010, P1-054.
4. **Allowed paths** — `.github/workflows/images.yml`, docs/registers.
5. **Forbidden changes** — No registry push or signing (needs the release identity and registry decision); no vulnerability gate yet (report-only scanning is a follow-up).
6. **Contracts and schemas** — Artifacts per image/platform: `<image>-<arch>.oci.tar` (OCI layout with SBOM + provenance attestations), `<image>-<arch>.metadata.json` (digest), `SHA256SUMS-<image>-<arch>`.
7. **Fixtures** — None.
8. **Implementation approach** — Buildx with QEMU for arm64, GitHub Actions cache per image/arch, `--sbom=true --provenance=mode=max`, OCI exporter so attestations are kept without pushing.
9. **Tests** — The workflow itself is the test: four builds must succeed and produce checksummed archives.
10. **Commands that must pass** — GitHub Actions `Images` workflow.
11. **Security/privacy impact** — Images run as non-root (P1-054); attestations record build inputs.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — Registry, signing identity (Sigstore/Notary) and digest pinning in production manifests need a release-owner decision.
15. **Required completion evidence** — COMPLETION_REPORT.md.
