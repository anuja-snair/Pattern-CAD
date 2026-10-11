"""Tenant-scoped database access (P1-033).

Every unit of work runs in one transaction that:
1. switches to the least-privilege ``pattern_app`` role (``SET LOCAL ROLE``), so
   PostgreSQL row-level security applies even if the login role is broader;
2. sets ``app.tenant_id`` / ``app.actor_id`` with ``SET LOCAL`` (reset at commit).

There is no code path that queries tenant data without a tenant context.
"""

from __future__ import annotations

import uuid
from collections.abc import Iterator
from contextlib import contextmanager

import psycopg
from psycopg.rows import dict_row


class Database:
    def __init__(self, dsn: str, app_role: str = "pattern_app") -> None:
        if not dsn:
            raise ValueError("database DSN is required")
        self.dsn = dsn
        self.app_role = app_role

    @contextmanager
    def tenant_tx(
        self, tenant_id: uuid.UUID, actor_id: uuid.UUID | None = None
    ) -> Iterator[psycopg.Connection[dict[str, object]]]:
        with psycopg.connect(self.dsn, row_factory=dict_row) as conn, conn.transaction():
            conn.execute(psycopg.sql.SQL("SET LOCAL ROLE {}").format(psycopg.sql.Identifier(self.app_role)))
            conn.execute("SELECT set_config('app.tenant_id', %s, true)", (str(tenant_id),))
            if actor_id is not None:
                conn.execute("SELECT set_config('app.actor_id', %s, true)", (str(actor_id),))
            yield conn
