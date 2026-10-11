-- P1-052: privacy-safe audit trail (M4-120).
-- Every audit event records its result, a reason when not successful, and the
-- policy version that decided it. Columns are additive with defaults, so
-- existing rows stay valid; the table remains append-only (0001 trigger).

ALTER TABLE pattern.audit_events
  ADD COLUMN result text NOT NULL DEFAULT 'success'
    CHECK (result IN ('success', 'denied', 'failed')),
  ADD COLUMN reason text CHECK (reason IS NULL OR length(reason) <= 500),
  ADD COLUMN policy_version text NOT NULL DEFAULT 'unversioned'
    CHECK (length(policy_version) BETWEEN 1 AND 100);

-- Audit summaries are small identifier/count maps, never payloads.
ALTER TABLE pattern.audit_events
  ADD CONSTRAINT audit_summary_bounded CHECK (pg_column_size(summary) <= 4096);

CREATE INDEX audit_events_aggregate ON pattern.audit_events (tenant_id, aggregate_id, occurred_at);
CREATE INDEX audit_events_time ON pattern.audit_events (tenant_id, occurred_at, audit_event_id);
