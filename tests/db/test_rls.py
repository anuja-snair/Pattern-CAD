"""Two-tenant RLS and immutability negative tests (P1-007, Sprint 1 gate)."""

from __future__ import annotations

import hashlib
import uuid

import psycopg
import pytest
from psycopg import errors

from .conftest import migrate, tenant_tx

A, B = uuid.uuid4(), uuid.uuid4()
ACTOR = uuid.uuid4()
SYNTH = "SYNTHETIC_NOT_FOR_PRODUCTION"


def sha(text: str) -> str:
    return hashlib.sha256(text.encode()).hexdigest()


@pytest.fixture
def seeded(owner: psycopg.Connection) -> dict[str, dict[str, uuid.UUID]]:
    """Two tenants, each with one project, artifact and working revision."""
    out: dict[str, dict[str, uuid.UUID]] = {}
    for label, tenant in (("a", A), ("b", B)):
        project, artifact, revision = uuid.uuid4(), uuid.uuid4(), uuid.uuid4()
        owner.execute(
            "INSERT INTO pattern.tenants VALUES (%s, %s, %s) ON CONFLICT DO NOTHING",
            (tenant, f"tenant-{label}-{tenant.hex[:6]}", label),
        )
        owner.execute(
            "INSERT INTO pattern.projects (tenant_id, project_id, name, garment_family,"
            " restriction_labels, created_by) VALUES (%s,%s,%s,'trouser',%s,%s)",
            (tenant, project, f"proj {label}", [SYNTH], ACTOR),
        )
        owner.execute(
            "INSERT INTO pattern.artifacts (tenant_id, artifact_id, sha256, media_type,"
            " size_bytes, object_key, created_by)"
            " VALUES (%s,%s,%s,'application/vnd.pattx',1,%s,%s)",
            (tenant, artifact, sha(str(artifact)), f"t/{tenant}/{artifact}", ACTOR),
        )
        owner.execute(
            "INSERT INTO pattern.pattern_revisions (tenant_id, revision_id, project_id,"
            " artifact_id, restriction_labels, engine_version, tolerance_profile, created_by)"
            " VALUES (%s,%s,%s,%s,%s,'0.1.0','SYNTHETIC_DEV@1',%s)",
            (tenant, revision, project, artifact, [SYNTH], ACTOR),
        )
        out[label] = {"tenant": tenant, "project": project, "artifact": artifact, "rev": revision}
    return out


def count(conn: psycopg.Connection, table: str) -> int:
    return conn.execute(f"SELECT count(*) FROM pattern.{table}").fetchone()[0]


def test_rls_enabled_and_forced_everywhere(owner: psycopg.Connection) -> None:
    rows = owner.execute(
        "SELECT relname, relrowsecurity, relforcerowsecurity FROM pg_class c"
        " JOIN pg_namespace n ON n.oid = c.relnamespace"
        " WHERE n.nspname = 'pattern' AND c.relkind = 'r'"
    ).fetchall()
    assert len(rows) == 14
    assert all(r[1] and r[2] for r in rows), rows


def test_app_role_is_not_privileged(owner: psycopg.Connection) -> None:
    r = owner.execute(
        "SELECT rolsuper, rolbypassrls FROM pg_roles WHERE rolname = 'pattern_app'"
    ).fetchone()
    assert r == (False, False)


def test_no_tenant_context_sees_nothing_and_cannot_write(app_conn, seeded) -> None:
    with tenant_tx(app_conn, None):
        for table in ("projects", "pattern_revisions", "artifacts", "tenants"):
            assert count(app_conn, table) == 0
    with pytest.raises(errors.InsufficientPrivilege):
        with tenant_tx(app_conn, None):
            app_conn.execute(
                "INSERT INTO pattern.projects (tenant_id, project_id, name, garment_family,"
                " created_by) VALUES (%s,%s,'x','trouser',%s)",
                (A, uuid.uuid4(), ACTOR),
            )


def test_tenant_sees_only_own_rows(app_conn, seeded) -> None:
    with tenant_tx(app_conn, A):
        ids = {r[0] for r in app_conn.execute("SELECT project_id FROM pattern.projects")}
        assert seeded["a"]["project"] in ids and seeded["b"]["project"] not in ids
        assert {r[0] for r in app_conn.execute("SELECT tenant_id FROM pattern.tenants")} == {A}
        # Direct ID substitution of another tenant's row returns nothing.
        row = app_conn.execute(
            "SELECT 1 FROM pattern.pattern_revisions WHERE revision_id = %s",
            (seeded["b"]["rev"],),
        ).fetchone()
        assert row is None


def test_cannot_insert_for_other_tenant(app_conn, seeded) -> None:
    with pytest.raises(errors.InsufficientPrivilege):
        with tenant_tx(app_conn, A):
            app_conn.execute(
                "INSERT INTO pattern.projects (tenant_id, project_id, name, garment_family,"
                " created_by) VALUES (%s,%s,'x','trouser',%s)",
                (B, uuid.uuid4(), ACTOR),
            )


def test_cannot_update_other_tenant_rows(app_conn, seeded) -> None:
    with tenant_tx(app_conn, A):
        cur = app_conn.execute(
            "UPDATE pattern.projects SET name = 'hijack' WHERE project_id = %s",
            (seeded["b"]["project"],),
        )
        assert cur.rowcount == 0


def test_cannot_reference_other_tenant_project(app_conn, seeded) -> None:
    with pytest.raises((errors.ForeignKeyViolation, errors.InsufficientPrivilege)):
        with tenant_tx(app_conn, A):
            app_conn.execute(
                "INSERT INTO pattern.pattern_revisions (tenant_id, revision_id, project_id,"
                " artifact_id, engine_version, tolerance_profile, created_by)"
                " VALUES (%s,%s,%s,%s,'0.1.0','SYNTHETIC_DEV@1',%s)",
                (A, uuid.uuid4(), seeded["b"]["project"], seeded["a"]["artifact"], ACTOR),
            )


def test_revision_content_is_immutable(app_conn, seeded) -> None:
    with pytest.raises(errors.RaiseException, match="immutable"):
        with tenant_tx(app_conn, A):
            app_conn.execute(
                "UPDATE pattern.pattern_revisions SET engine_version = 'x' WHERE revision_id = %s",
                (seeded["a"]["rev"],),
            )


def test_revision_cannot_be_deleted(owner, seeded) -> None:
    # Even the owner role is refused by the trigger.
    with pytest.raises(errors.RaiseException, match="append-only"):
        owner.execute(
            "DELETE FROM pattern.pattern_revisions WHERE revision_id = %s", (seeded["a"]["rev"],)
        )


def test_app_role_has_no_delete_privilege(app_conn, seeded) -> None:
    with pytest.raises(errors.InsufficientPrivilege):
        with tenant_tx(app_conn, A):
            app_conn.execute("DELETE FROM pattern.projects")


def test_status_transitions_and_synthetic_guard(app_conn, seeded) -> None:
    rev = seeded["a"]["rev"]

    def set_status(s: str) -> None:
        with tenant_tx(app_conn, A):
            app_conn.execute(
                "UPDATE pattern.pattern_revisions SET status = %s WHERE revision_id = %s", (s, rev)
            )

    with pytest.raises(errors.RaiseException, match="illegal revision transition"):
        set_status("approved")  # working -> approved skips submission
    set_status("submitted")
    set_status("approved")
    with pytest.raises(errors.RaiseException, match="synthetic revision cannot"):
        set_status("production_ready")


def test_approvals_and_audit_are_append_only(app_conn, owner, seeded) -> None:
    approval, audit = uuid.uuid4(), uuid.uuid4()
    with tenant_tx(app_conn, A):
        app_conn.execute(
            "INSERT INTO pattern.approvals (tenant_id, approval_id, revision_id, decision,"
            " artifact_sha256, approver_id, idempotency_key)"
            " VALUES (%s,%s,%s,'submitted',%s,%s,%s)",
            (A, approval, seeded["a"]["rev"], sha("x"), ACTOR, "idem-" + approval.hex),
        )
        app_conn.execute(
            "INSERT INTO pattern.audit_events (tenant_id, audit_event_id, actor_id, action,"
            " aggregate_type, aggregate_id, trace_id)"
            " VALUES (%s,%s,%s,'submit','revision',%s,'t1')",
            (A, audit, ACTOR, seeded["a"]["rev"]),
        )
    for table in ("approvals", "audit_events"):
        with pytest.raises(errors.RaiseException, match="append-only"):
            owner.execute(f"DELETE FROM pattern.{table}")


def test_outbox_published_once(app_conn, seeded) -> None:
    ev = uuid.uuid4()
    with tenant_tx(app_conn, A):
        app_conn.execute(
            "INSERT INTO pattern.outbox_events (tenant_id, event_id, schema_id, aggregate_id,"
            " revision, actor_id, trace_id, payload) VALUES (%s,%s,'x.v1',%s,1,%s,'t','{}')",
            (A, ev, seeded["a"]["project"], ACTOR),
        )
        app_conn.execute(
            "UPDATE pattern.outbox_events SET published_at = now() WHERE event_id = %s", (ev,)
        )
    with pytest.raises(errors.RaiseException, match="published once"):
        with tenant_tx(app_conn, A):
            app_conn.execute(
                "UPDATE pattern.outbox_events SET published_at = now() WHERE event_id = %s", (ev,)
            )


def test_global_catalogue_readable_not_writable(app_conn, owner, seeded) -> None:
    rights = uuid.uuid4()
    owner.execute(
        "INSERT INTO pattern.rights_records (rights_record_id, tenant_id, owner_name, evidence_ref,"
        " permitted_uses, redistribution_policy, effective_from)"
        " VALUES (%s, NULL, 'synthetic', 'n/a', ARRAY['retrieval'], 'none', '2026-01-01')",
        (rights,),
    )
    with tenant_tx(app_conn, A):
        assert app_conn.execute(
            "SELECT 1 FROM pattern.rights_records WHERE rights_record_id = %s", (rights,)
        ).fetchone()
    with pytest.raises(errors.InsufficientPrivilege):
        with tenant_tx(app_conn, A):
            app_conn.execute(
                "INSERT INTO pattern.catalog_assets (asset_id, tenant_id, kind, code, version,"
                " lifecycle, rights_record_id, manifest)"
                " VALUES (%s, NULL, 'block_template', 'mock_trouser', 1, 'draft', %s, '{}')",
                (uuid.uuid4(), rights),
            )


def test_migrations_are_idempotent_and_immutable(db_url, tmp_path) -> None:
    root = migrate.ROOT / "migrations"
    assert migrate.migrate(db_url, root) == []
    assert migrate.migrate(db_url, root, check_only=True) == []
    tampered = tmp_path / "migrations"
    tampered.mkdir()
    for f in root.glob("*.sql"):
        (tampered / f.name).write_bytes(f.read_bytes() + b"\n-- edit\n")
    with pytest.raises(migrate.MigrationError, match="immutable"):
        migrate.migrate(db_url, tampered)
