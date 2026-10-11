# ISSUE_PACKET — P1-008

1. **Objective** — React workspace shell (`apps/web`) and the shared command registry (`packages/command_registry`): all Phase 1 command IDs, permissions, shortcut profiles as data, one dispatch path. Phase 1 / Sprint 1 / M1. Risk: Low–Medium.
2. **Controlling requirements** — Phase 1 "Screen and Navigation Specification" (route map, stepper, CAD workspace regions, 18 command IDs, state rules, minimum screen acceptance); FND-050 (React never mutates CGDM; every control maps to one command ID); M1-E4 (shortcuts as data, conflict detection, disabled reasons, no Gerber trade dress); MOI §4.7 (no default tenant).
3. **Dependencies** — P1-002.
4. **Allowed paths** — `apps/web/**`, `packages/command_registry/**`, `package.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `tsconfig.base.json`, docs/registers; removal of `tools/toolchain_probe/node` (superseded, D-0003).
5. **Forbidden** — No TypeScript geometry (FND-090); no persisted UI state in geometry; no API client generation (later); no real auth.
6. **Contracts** — Command ID list (mirrors Phase 1 spec); `CommandInvocation {commandId,args}` emitted to a host-injected sink.
7. **Fixtures** — In-memory demo tenant/project metadata only (synthetic, no geometry).
8. **Approach** — Small typed router (no router dependency); explicit tenant gate; stepper; workspace layout (top/left/canvas/right/prompt rail); command palette (Ctrl/⌘+K); global online/saved/units status; synthetic banner; loading/empty/error states.
9. **Tests** — Registry: catalogue completeness, view/selection never domain, availability reasons, permission reasons, shortcut normalisation/conflicts/unknown IDs, platform-equivalent shortcuts, identical payloads per source, disabled never reaches sink. Shell: routes, tenant gate, synthetic banner + stepper, disabled reason without dispatch, button/shortcut/palette equivalence, palette lists 18 commands with reasons.
10. **Commands** — `pnpm install --frozen-lockfile`, `pnpm -r run typecheck`, `pnpm -r run test`, `pnpm --filter @pattern-cad/web build`.
11. **Security/privacy** — No sensitive values in URLs (tenant held in memory); same response for missing vs. foreign project.
12. **Migration** — None.
13. **Rollback** — Revert commit.
14. **Stop conditions** — None.
15. **Evidence** — COMPLETION_REPORT.md.
