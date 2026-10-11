# ISSUE_PACKET — P1-058

1. **Objective** — Automated, repeatable backup/restore drill: install, seed real data through the API, back up, destroy everything, reinstall, restore, verify byte-identical artifacts and identical inventory, exercise the backup-first upgrade and the data-preserving uninstall. Phase 1 / Sprint 6 / M5. Risk: High.
2. **Controlling requirements** — M4-060 (backup includes database plus versioned objects; restoration is regularly tested), Phase 1 'Private Compose' (paired database/object backups), Sprint 6 exit 'Private install/upgrade/backup/restore/uninstall pass on supported machines'.
3. **Dependencies** — P1-034, P1-052, P1-054.
4. **Allowed paths** — `.github/workflows/images.yml` (drill job), `tools/drill/drill.py`, docs/registers.
5. **Forbidden changes** — No managed-cloud SaaS drill (no SaaS environment exists yet — stop condition recorded); no point-in-time recovery.
6. **Contracts and schemas** — Drill steps: preflight → install --evaluation → bootstrap organisation → create project → kernel-generated package → upload + submit → backup → uninstall --delete-data → install → restore (checksums, inventory digest, object verification) → API verification (status, checksum, byte-identical download) → upgrade (backup first) → verify again → uninstall keeps volumes.
7. **Fixtures** — Synthetic package generated inside the API image by `pattern-kernel synthetic-package` for the drill's own tenant and project.
8. **Implementation approach** — Everything runs through the real images, Compose file and `atelier.sh`; verification goes through the public API, not the database.
9. **Tests** — The workflow job is the test.
10. **Commands that must pass** — GitHub Actions `Images and private-edition drill` → `drill` job.
11. **Security/privacy impact** — Drill uses evaluation identity on localhost only.
12. **Migration impact** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — STOP: a SaaS drill needs a provisioned SaaS environment (managed PostgreSQL + object storage) and an owner — not available in Phase 1. The private drill uses the same migrations, schema and object layout; the SaaS drill remains an open release-evidence item (R-0012).
15. **Required completion evidence** — COMPLETION_REPORT.md and the workflow run ID in RELEASE_EVIDENCE_REGISTER.md.
