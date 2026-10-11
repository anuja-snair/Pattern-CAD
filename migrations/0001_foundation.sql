-- 0001_foundation.sql — Phase 1 foundation schema and tenant RLS baseline (P1-007)
--
-- Controlling: Phase 1 "Database and API Contracts"; FND-030/080/100; M4-010/030/040.
-- Immutable after shared deployment: corrections go in a new migration
-- (tools/db/migrate.py refuses a changed checksum).
--
-- Tenancy model
--   * Every tenant-owned row has NOT NULL tenant_id. Global catalogue/rights rows
--     use tenant_id IS NULL and are read-only to the application role.
--   * The application connects as `pattern_app` (not the table owner) and sets
--     `app.tenant_id` / `app.actor_id` with SET LOCAL inside each transaction.
--   * RLS is ENABLED and FORCED on every table. When app.tenant_id is unset the
--     helper returns NULL, so policies match nothing and inserts fail: there is
--     no default tenant.
--   * Cross-tenant references are impossible: child tables use composite
--     foreign keys (tenant_id, parent_id).
--   * Pattern geometry is never stored here; revisions point to content-addressed
--     .pattx artifacts.

-- Transaction control is provided by tools/db/migrate.py (one transaction per
-- file, together with the ledger row). Files must not contain BEGIN/COMMIT.

-- ---------------------------------------------------------------- roles
DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pattern_app') THEN
    CREATE ROLE pattern_app NOLOGIN NOSUPERUSER NOBYPASSRLS;
  END IF;
END
$$;

CREATE EXTENSION IF NOT EXISTS vector;  -- retrieval (P1-038); proves stack availability

CREATE SCHEMA IF NOT EXISTS pattern;
GRANT USAGE ON SCHEMA pattern TO pattern_app;
SET search_path = pattern, public;

-- ---------------------------------------------------------------- helpers
CREATE FUNCTION pattern.current_tenant() RETURNS uuid
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid
$$;

CREATE FUNCTION pattern.current_actor() RETURNS uuid
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT NULLIF(current_setting('app.actor_id', true), '')::uuid
$$;

-- Append-only enforcement for immutable evidence tables.
CREATE FUNCTION pattern.forbid_mutation() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  RAISE EXCEPTION 'table %.% is append-only (% refused)', TG_TABLE_SCHEMA, TG_TABLE_NAME, TG_OP
    USING ERRCODE = 'P0001';
END
$$;

CREATE DOMAIN pattern.sha256_hex AS text CHECK (VALUE ~ '^[0-9a-f]{64}$');
CREATE DOMAIN pattern.code_text AS text CHECK (VALUE ~ '^[a-z][a-z0-9_.-]{1,63}$');

-- ---------------------------------------------------------------- tenants & identity
CREATE TABLE pattern.tenants (
  tenant_id     uuid PRIMARY KEY,
  slug          pattern.code_text NOT NULL UNIQUE,
  display_name  text NOT NULL CHECK (length(display_name) BETWEEN 1 AND 200),
  created_at    timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE pattern.users (
  user_id       uuid PRIMARY KEY,
  oidc_issuer   text NOT NULL,
  oidc_subject  text NOT NULL,
  display_name  text NOT NULL CHECK (length(display_name) BETWEEN 1 AND 200),
  created_at    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (oidc_issuer, oidc_subject)
);

CREATE TABLE pattern.tenant_memberships (
  tenant_id   uuid NOT NULL REFERENCES pattern.tenants(tenant_id),
  user_id     uuid NOT NULL REFERENCES pattern.users(user_id),
  role        text NOT NULL CHECK (role IN (
                'tenant_admin', 'pattern_sme', 'pattern_maker', 'measurement_operator',
                'production_operator', 'viewer', 'service_integration')),
  created_at  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, user_id, role)
);

-- ---------------------------------------------------------------- rights & catalogue
CREATE TABLE pattern.rights_records (
  rights_record_id       uuid PRIMARY KEY,
  tenant_id              uuid REFERENCES pattern.tenants(tenant_id),   -- NULL = global
  owner_name             text NOT NULL,
  evidence_ref           text NOT NULL,
  permitted_uses         text[] NOT NULL CHECK (permitted_uses <@ ARRAY[
                           'retrieval','transformation','display','export','training']::text[]),
  geography              text,
  redistribution_policy  text NOT NULL,
  effective_from         date NOT NULL,
  expires_at             date,
  created_at             timestamptz NOT NULL DEFAULT now(),
  CHECK (expires_at IS NULL OR expires_at >= effective_from),
  UNIQUE (tenant_id, rights_record_id)
);

CREATE TABLE pattern.artifacts (
  tenant_id    uuid NOT NULL REFERENCES pattern.tenants(tenant_id),
  artifact_id  uuid NOT NULL,
  sha256       pattern.sha256_hex NOT NULL,
  media_type   text NOT NULL,
  size_bytes   bigint NOT NULL CHECK (size_bytes >= 0),
  object_key   text NOT NULL,
  created_by   uuid NOT NULL,
  created_at   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, artifact_id),
  UNIQUE (tenant_id, sha256)
);

CREATE TABLE pattern.catalog_assets (
  asset_id            uuid PRIMARY KEY,
  tenant_id           uuid REFERENCES pattern.tenants(tenant_id),     -- NULL = global
  kind                text NOT NULL CHECK (kind IN (
                        'block_template','drafting_recipe','alteration_rule',
                        'measurement_definition','pom_definition')),
  code                pattern.code_text NOT NULL,
  version             integer NOT NULL CHECK (version >= 1),
  lifecycle           text NOT NULL CHECK (lifecycle IN ('draft','approved','retired')),
  rights_record_id    uuid NOT NULL REFERENCES pattern.rights_records(rights_record_id),
  restriction_labels  text[] NOT NULL DEFAULT '{}',
  manifest            jsonb NOT NULL,
  created_at          timestamptz NOT NULL DEFAULT now(),
  UNIQUE NULLS NOT DISTINCT (tenant_id, kind, code, version)
);

-- ---------------------------------------------------------------- projects & revisions
CREATE TABLE pattern.projects (
  tenant_id           uuid NOT NULL REFERENCES pattern.tenants(tenant_id),
  project_id          uuid NOT NULL,
  name                text NOT NULL CHECK (length(name) BETWEEN 1 AND 200),
  garment_family      pattern.code_text NOT NULL,
  restriction_labels  text[] NOT NULL DEFAULT '{}',
  row_version         integer NOT NULL DEFAULT 1,       -- optimistic concurrency (If-Match)
  created_by          uuid NOT NULL,
  created_at          timestamptz NOT NULL DEFAULT now(),
  updated_at          timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, project_id)
);

CREATE TABLE pattern.pattern_revisions (
  tenant_id           uuid NOT NULL,
  revision_id         uuid NOT NULL,
  project_id          uuid NOT NULL,
  parent_revision_id  uuid,
  artifact_id         uuid NOT NULL,
  status              text NOT NULL DEFAULT 'working' CHECK (status IN (
                        'working','submitted','approved','production_ready','superseded','rejected')),
  restriction_labels  text[] NOT NULL DEFAULT '{}',
  engine_version      text NOT NULL,
  tolerance_profile   text NOT NULL,
  summary             jsonb NOT NULL DEFAULT '{}'::jsonb,   -- derived, non-editable view
  created_by          uuid NOT NULL,
  created_at          timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, revision_id),
  FOREIGN KEY (tenant_id, project_id) REFERENCES pattern.projects(tenant_id, project_id),
  FOREIGN KEY (tenant_id, artifact_id) REFERENCES pattern.artifacts(tenant_id, artifact_id),
  FOREIGN KEY (tenant_id, parent_revision_id)
    REFERENCES pattern.pattern_revisions(tenant_id, revision_id),
  CHECK (parent_revision_id IS NULL OR parent_revision_id <> revision_id)
);

-- Revisions are immutable except for lifecycle status moving along allowed edges.
-- A synthetic revision can never become production_ready (Phase 1 restriction).
CREATE FUNCTION pattern.guard_revision_update() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF (to_jsonb(NEW) - 'status') IS DISTINCT FROM (to_jsonb(OLD) - 'status') THEN
    RAISE EXCEPTION 'pattern revision content is immutable; create a child revision'
      USING ERRCODE = 'P0001';
  END IF;
  IF NEW.status = OLD.status THEN
    RETURN NEW;
  END IF;
  IF NOT ((OLD.status, NEW.status) IN (
      ('working','submitted'), ('working','rejected'),
      ('submitted','approved'), ('submitted','rejected'), ('submitted','working'),
      ('approved','production_ready'), ('approved','superseded'),
      ('production_ready','superseded'))) THEN
    RAISE EXCEPTION 'illegal revision transition % -> %', OLD.status, NEW.status
      USING ERRCODE = 'P0001';
  END IF;
  IF NEW.status = 'production_ready'
     AND 'SYNTHETIC_NOT_FOR_PRODUCTION' = ANY (OLD.restriction_labels) THEN
    RAISE EXCEPTION 'synthetic revision cannot become production_ready'
      USING ERRCODE = 'P0001';
  END IF;
  RETURN NEW;
END
$$;

CREATE TRIGGER pattern_revisions_guard BEFORE UPDATE ON pattern.pattern_revisions
  FOR EACH ROW EXECUTE FUNCTION pattern.guard_revision_update();
CREATE TRIGGER pattern_revisions_no_delete BEFORE DELETE ON pattern.pattern_revisions
  FOR EACH ROW EXECUTE FUNCTION pattern.forbid_mutation();
CREATE TRIGGER artifacts_append_only BEFORE UPDATE OR DELETE ON pattern.artifacts
  FOR EACH ROW EXECUTE FUNCTION pattern.forbid_mutation();

-- ---------------------------------------------------------------- intake records
CREATE TABLE pattern.body_profiles (
  tenant_id        uuid NOT NULL REFERENCES pattern.tenants(tenant_id),
  body_profile_id  uuid NOT NULL,
  project_id       uuid,
  schema_version   text NOT NULL,
  payload          jsonb NOT NULL,     -- sensitive: never logged, never in events
  created_by       uuid NOT NULL,
  created_at       timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, body_profile_id),
  FOREIGN KEY (tenant_id, project_id) REFERENCES pattern.projects(tenant_id, project_id)
);

CREATE TABLE pattern.style_specs (
  tenant_id       uuid NOT NULL REFERENCES pattern.tenants(tenant_id),
  style_spec_id   uuid NOT NULL,
  project_id      uuid,
  schema_version  text NOT NULL,
  payload         jsonb NOT NULL,
  created_by      uuid NOT NULL,
  created_at      timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, style_spec_id),
  FOREIGN KEY (tenant_id, project_id) REFERENCES pattern.projects(tenant_id, project_id)
);

-- ---------------------------------------------------------------- jobs, approvals, audit, outbox
CREATE TABLE pattern.generation_jobs (
  tenant_id           uuid NOT NULL REFERENCES pattern.tenants(tenant_id),
  job_id              uuid NOT NULL,
  project_id          uuid NOT NULL,
  idempotency_key     text NOT NULL CHECK (length(idempotency_key) BETWEEN 8 AND 128),
  state               text NOT NULL DEFAULT 'queued' CHECK (state IN (
                        'queued','running','waiting_for_input','succeeded','failed','cancelled')),
  input_refs          jsonb NOT NULL,
  output_revision_id  uuid,
  engine_version      text,
  failure_category    text,
  created_by          uuid NOT NULL,
  created_at          timestamptz NOT NULL DEFAULT now(),
  updated_at          timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, job_id),
  UNIQUE (tenant_id, idempotency_key),
  FOREIGN KEY (tenant_id, project_id) REFERENCES pattern.projects(tenant_id, project_id),
  FOREIGN KEY (tenant_id, output_revision_id)
    REFERENCES pattern.pattern_revisions(tenant_id, revision_id)
);

CREATE TABLE pattern.approvals (
  tenant_id        uuid NOT NULL,
  approval_id      uuid NOT NULL,
  revision_id      uuid NOT NULL,
  decision         text NOT NULL CHECK (decision IN (
                     'submitted','approved','rejected','production_ready','superseded')),
  artifact_sha256  pattern.sha256_hex NOT NULL,     -- checksum-bound review
  approver_id      uuid NOT NULL,
  reason           text,
  idempotency_key  text NOT NULL,
  created_at       timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, approval_id),
  UNIQUE (tenant_id, idempotency_key),
  FOREIGN KEY (tenant_id, revision_id) REFERENCES pattern.pattern_revisions(tenant_id, revision_id)
);
CREATE TRIGGER approvals_append_only BEFORE UPDATE OR DELETE ON pattern.approvals
  FOR EACH ROW EXECUTE FUNCTION pattern.forbid_mutation();

CREATE TABLE pattern.audit_events (
  tenant_id       uuid NOT NULL REFERENCES pattern.tenants(tenant_id),
  audit_event_id  uuid NOT NULL,
  actor_id        uuid NOT NULL,
  action          text NOT NULL,
  aggregate_type  text NOT NULL,
  aggregate_id    uuid NOT NULL,
  trace_id        text NOT NULL,
  summary         jsonb NOT NULL DEFAULT '{}'::jsonb,   -- privacy-safe summary only
  occurred_at     timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, audit_event_id)
);
CREATE TRIGGER audit_events_append_only BEFORE UPDATE OR DELETE ON pattern.audit_events
  FOR EACH ROW EXECUTE FUNCTION pattern.forbid_mutation();

CREATE TABLE pattern.outbox_events (
  tenant_id       uuid NOT NULL REFERENCES pattern.tenants(tenant_id),
  event_id        uuid NOT NULL,
  schema_id       text NOT NULL,
  aggregate_id    uuid NOT NULL,
  revision        bigint NOT NULL,
  actor_id        uuid NOT NULL,
  trace_id        text NOT NULL,
  payload         jsonb NOT NULL,
  occurred_at     timestamptz NOT NULL DEFAULT now(),
  published_at    timestamptz,
  PRIMARY KEY (tenant_id, event_id)
);

-- Outbox rows are immutable except for marking publication once.
CREATE FUNCTION pattern.guard_outbox_update() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF (to_jsonb(NEW) - 'published_at') IS DISTINCT FROM (to_jsonb(OLD) - 'published_at')
     OR OLD.published_at IS NOT NULL THEN
    RAISE EXCEPTION 'outbox event may only be marked published once' USING ERRCODE = 'P0001';
  END IF;
  RETURN NEW;
END
$$;
CREATE TRIGGER outbox_guard BEFORE UPDATE ON pattern.outbox_events
  FOR EACH ROW EXECUTE FUNCTION pattern.guard_outbox_update();
CREATE INDEX outbox_unpublished ON pattern.outbox_events (occurred_at) WHERE published_at IS NULL;

-- ---------------------------------------------------------------- row-level security
DO $$
DECLARE
  t text;
BEGIN
  FOREACH t IN ARRAY ARRAY[
    'tenants','users','tenant_memberships','rights_records','artifacts','catalog_assets',
    'projects','pattern_revisions','body_profiles','style_specs','generation_jobs',
    'approvals','audit_events','outbox_events']
  LOOP
    EXECUTE format('ALTER TABLE pattern.%I ENABLE ROW LEVEL SECURITY', t);
    EXECUTE format('ALTER TABLE pattern.%I FORCE ROW LEVEL SECURITY', t);
  END LOOP;

  -- Strictly tenant-owned tables: one policy for every command.
  FOREACH t IN ARRAY ARRAY[
    'tenant_memberships','artifacts','projects','pattern_revisions','body_profiles',
    'style_specs','generation_jobs','approvals','audit_events','outbox_events']
  LOOP
    EXECUTE format(
      'CREATE POLICY tenant_isolation ON pattern.%I TO pattern_app '
      'USING (tenant_id = pattern.current_tenant()) '
      'WITH CHECK (tenant_id = pattern.current_tenant())', t);
  END LOOP;
END
$$;

CREATE POLICY tenant_self ON pattern.tenants TO pattern_app
  USING (tenant_id = pattern.current_tenant());

CREATE POLICY member_users ON pattern.users TO pattern_app
  USING (EXISTS (SELECT 1 FROM pattern.tenant_memberships m
                 WHERE m.user_id = users.user_id AND m.tenant_id = pattern.current_tenant()));

-- Global rows (tenant_id IS NULL) are readable; only own-tenant rows are writable.
CREATE POLICY read_own_or_global ON pattern.rights_records FOR SELECT TO pattern_app
  USING (tenant_id IS NULL OR tenant_id = pattern.current_tenant());
CREATE POLICY write_own ON pattern.rights_records FOR INSERT TO pattern_app
  WITH CHECK (tenant_id = pattern.current_tenant());
CREATE POLICY read_own_or_global ON pattern.catalog_assets FOR SELECT TO pattern_app
  USING (tenant_id IS NULL OR tenant_id = pattern.current_tenant());
CREATE POLICY write_own ON pattern.catalog_assets FOR INSERT TO pattern_app
  WITH CHECK (tenant_id = pattern.current_tenant());

-- ---------------------------------------------------------------- grants (least privilege)
GRANT SELECT ON pattern.tenants, pattern.users TO pattern_app;
GRANT SELECT, INSERT ON pattern.tenant_memberships, pattern.rights_records,
  pattern.catalog_assets, pattern.artifacts, pattern.approvals, pattern.audit_events
  TO pattern_app;
GRANT SELECT, INSERT, UPDATE ON pattern.projects, pattern.pattern_revisions,
  pattern.body_profiles, pattern.style_specs, pattern.generation_jobs, pattern.outbox_events
  TO pattern_app;
GRANT EXECUTE ON FUNCTION pattern.current_tenant(), pattern.current_actor() TO pattern_app;

