"""Explicit tenant and actor context (FND-100, MOI §4.7: no default tenant).

Identity sources:
* ``oidc`` — bearer access token validated by :class:`auth.TokenVerifier`; the
  caller selects a tenant with ``X-Tenant-Id`` and must hold a membership there.
* ``dev_header`` — development/tests only (refused in production): tenant, actor
  and roles from ``X-Tenant-Id`` / ``X-Actor-Id`` / ``X-Roles``.
* ``none`` — every tenant-scoped endpoint fails closed.
"""

from __future__ import annotations

import uuid
from dataclasses import dataclass, field
from typing import Annotated

from fastapi import Depends, Header, Request

from .auth import InvalidTokenError, TokenVerifier
from .errors import ApiError
from .membership import MembershipDirectory
from .settings import AuthMode, Settings


@dataclass(frozen=True)
class TenantContext:
    tenant_id: uuid.UUID
    actor_id: uuid.UUID
    roles: frozenset[str] = field(default_factory=frozenset)


def _parse(value: str | None, name: str) -> uuid.UUID:
    if not value:
        raise ApiError(400, "tenant_context_required", f"{name} is required.")
    try:
        parsed = uuid.UUID(value)
    except ValueError:
        raise ApiError(400, "tenant_context_invalid", f"{name} must be a UUID.") from None
    if parsed.int == 0 or str(parsed) != value:
        raise ApiError(400, "tenant_context_invalid", f"{name} must be a canonical UUID.")
    return parsed


def get_settings(request: Request) -> Settings:
    settings: Settings = request.app.state.settings
    return settings


class UnauthenticatedError(ApiError):
    def __init__(self, reason: str) -> None:
        super().__init__(401, "unauthenticated", "Authentication required.")
        self.reason = reason


def require_tenant(
    request: Request,
    settings: Annotated[Settings, Depends(get_settings)],
    authorization: Annotated[str | None, Header()] = None,
    x_tenant_id: Annotated[str | None, Header()] = None,
    x_actor_id: Annotated[str | None, Header()] = None,
    x_roles: Annotated[str | None, Header()] = None,
) -> TenantContext:
    if settings.auth_mode is AuthMode.NONE:
        raise ApiError(401, "authentication_not_configured", "Authentication is not configured.")
    if settings.auth_mode is AuthMode.DEV_HEADER:
        roles = frozenset(r.strip() for r in (x_roles or "").split(",") if r.strip())
        return TenantContext(
            tenant_id=_parse(x_tenant_id, "X-Tenant-Id"),
            actor_id=_parse(x_actor_id, "X-Actor-Id"),
            roles=roles,
        )
    # OIDC
    if not authorization or not authorization.startswith("Bearer "):
        raise UnauthenticatedError("missing bearer token")
    verifier: TokenVerifier = request.app.state.token_verifier
    try:
        principal = verifier.verify(authorization.removeprefix("Bearer ").strip())
    except InvalidTokenError as exc:
        raise UnauthenticatedError(exc.reason) from None
    tenant_id = _parse(x_tenant_id, "X-Tenant-Id")
    directory: MembershipDirectory = request.app.state.membership_directory
    m = directory.resolve(principal, tenant_id)
    if m is None:
        raise ApiError(403, "tenant_access_denied", "No access to the selected organisation.")
    return TenantContext(tenant_id=tenant_id, actor_id=m.user_id, roles=m.roles)


Tenant = Annotated[TenantContext, Depends(require_tenant)]
