"""Tenant-scoped read access for retrieval (same contract as pattern_api.db).

Every query runs inside one transaction that switches to the least-privilege
``pattern_app`` role and sets ``app.tenant_id``, so row-level security applies.
"""

from __future__ import annotations

import uuid
from collections.abc import Iterator
from contextlib import contextmanager

import psycopg
from psycopg import sql
from psycopg.rows import dict_row


class TenantDb:
    def __init__(self, dsn: str, app_role: str = "pattern_app") -> None:
        if not dsn:
            raise ValueError("database DSN is required")
        self.dsn = dsn
        self.app_role = app_role

    @contextmanager
    def tenant_tx(self, tenant_id: uuid.UUID) -> Iterator[psycopg.Connection[dict[str, object]]]:
        with psycopg.connect(self.dsn, row_factory=dict_row) as conn, conn.transaction():
            conn.execute(sql.SQL("SET LOCAL ROLE {}").format(sql.Identifier(self.app_role)))
            conn.execute("SELECT set_config('app.tenant_id', %s, true)", (str(tenant_id),))
            yield conn
