"""Tenant membership resolution (P1-031/P1-032).

Maps an authenticated principal plus an explicitly selected tenant to a user and
roles. A principal without a membership in the selected tenant gets the same
answer whether or not the tenant exists (no tenant enumeration).
"""

from __future__ import annotations

import uuid
from dataclasses import dataclass, field
from typing import Protocol

from .auth import Principal


@dataclass(frozen=True)
class Membership:
    user_id: uuid.UUID
    roles: frozenset[str]


class MembershipDirectory(Protocol):
    def resolve(self, principal: Principal, tenant_id: uuid.UUID) -> Membership | None: ...


@dataclass
class InMemoryDirectory:
    """Development/test directory. Production uses the database (P1-033)."""

    entries: dict[tuple[str, str, uuid.UUID], Membership] = field(default_factory=dict)

    def add(self, issuer: str, subject: str, tenant_id: uuid.UUID, m: Membership) -> None:
        self.entries[(issuer, subject, tenant_id)] = m

    def resolve(self, principal: Principal, tenant_id: uuid.UUID) -> Membership | None:
        return self.entries.get((principal.issuer, principal.subject, tenant_id))
