# ISSUE_PACKET — P1-031

1. **Objective** — OIDC Authorization Code + PKCE: strict bearer access-token validation in the API, membership-scoped tenant context, and PKCE helpers for public clients (Python + web). Phase 1 / Sprint 4 / M4. **Risk: High.**
2. **Controlling requirements** — M4-110 (OIDC Authorization Code + PKCE for public clients; short-lived access tokens; authentication delegated to an approved IdP); FND-100 / MOI §4.7 (explicit tenant context, no default tenant); Sprint 4 gate ('OIDC/PKCE and action authorization pass negative tests').
3. **Dependencies** — P1-006, P1-007.
4. **Allowed paths** — `services/api/src/pattern_api/{auth.py,membership.py,tenancy.py,settings.py,app.py,errors.py,routers/context.py}`, `services/api/tests/test_oidc.py`, `services/api/pyproject.toml`, `uv.lock`, `apps/web/src/auth/**`, `contracts/openapi/openapi.json`, docs/registers.
5. **Forbidden changes** — No IdP choice or hosting (OWNER_REQUIRED); no refresh-token/session server (public clients refresh with the IdP); no MFA/step-up policy (later, with approvals UI).
6. **Contracts and schemas** — `auth_mode = oidc` with `PATTERN_OIDC_ISSUER`, `PATTERN_OIDC_AUDIENCE`, `PATTERN_OIDC_JWKS_FILE`; 401 responses carry `WWW-Authenticate: Bearer error="invalid_token"`; `/v1/context` now also returns `roles`.
7. **Fixtures** — Locally generated RSA/EC keys and JWKS in tests (no network).
8. **Implementation approach** — PyJWT with RS256/ES256 allowlist, kid-selected keys from a static JWKS, exact iss/aud, required exp/iat/sub, bounded leeway/lifetime/size; principal + explicit `X-Tenant-Id` resolved through a `MembershipDirectory` (in-memory now, DB-backed in P1-033); identical 403 for non-member and nonexistent tenants; rejection reasons never returned to callers. PKCE S256 verifier/challenge/URL builders; web callback state validation.
9. **Tests** — 22 new Python tests (incl. 14 invalid-token cases and `alg=none`) + 4 web tests.
10. **Commands that must pass** — `uv run pytest services/api`, ruff, mypy strict, `pnpm -r run typecheck/test`, `validate_contracts.py` (OpenAPI regenerated).
11. **Security/privacy impact** — Security-relevant by definition; recorded as human-review debt.
12. **Migration impact** — None.
13. **Rollback** — Revert commit (auth_mode defaults remain `none`).
14. **Stop conditions** — IdP selection, client registrations and MFA policy are OWNER_REQUIRED / SECURITY_REVIEW_REQUIRED.
15. **Required completion evidence** — COMPLETION_REPORT.md.
