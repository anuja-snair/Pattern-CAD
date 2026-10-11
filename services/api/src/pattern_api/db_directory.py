"""Database-backed membership directory (P1-033)."""

from __future__ import annotations

import uuid

from .auth import Principal
from .db import Database
from .membership import Membership


class DbDirectory:
    def __init__(self, db: Database) -> None:
        self.db = db

    def resolve(self, principal: Principal, tenant_id: uuid.UUID) -> Membership | None:
        with self.db.tenant_tx(tenant_id) as conn:
            rows = conn.execute(
                "SELECT u.user_id, m.role FROM pattern.users u"
                " JOIN pattern.tenant_memberships m ON m.user_id = u.user_id"
                " WHERE u.oidc_issuer = %s AND u.oidc_subject = %s AND m.tenant_id = %s",
                (principal.issuer, principal.subject, tenant_id),
            ).fetchall()
        if not rows:
            return None
        user_id = rows[0]["user_id"]
        assert isinstance(user_id, uuid.UUID)
        return Membership(user_id=user_id, roles=frozenset(str(r["role"]) for r in rows))
