"""Explicit tenant and actor context (FND-100, MOI §4.7: no default tenant).

Phase 1 Sprint 1 provides only the dependency contract. Until OIDC lands
(P1-031) the sole identity source is the ``dev_header`` mode, which is refused in
production. With ``auth_mode=none`` every tenant-scoped endpoint fails closed.
"""

from __future__ import annotations

import uuid
from dataclasses import dataclass
from typing import Annotated

from fastapi import Depends, Header, Request

from .errors import ApiError
from .settings import AuthMode, Settings


@dataclass(frozen=True)
class TenantContext:
    tenant_id: uuid.UUID
    actor_id: uuid.UUID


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


def require_tenant(
    settings: Annotated[Settings, Depends(get_settings)],
    x_tenant_id: Annotated[str | None, Header()] = None,
    x_actor_id: Annotated[str | None, Header()] = None,
) -> TenantContext:
    if settings.auth_mode is AuthMode.NONE:
        raise ApiError(401, "authentication_not_configured", "Authentication is not configured.")
    return TenantContext(
        tenant_id=_parse(x_tenant_id, "X-Tenant-Id"),
        actor_id=_parse(x_actor_id, "X-Actor-Id"),
    )


Tenant = Annotated[TenantContext, Depends(require_tenant)]
