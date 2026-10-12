"""Privacy-safe audit trail (P1-052; M4-120).

Every audit event carries actor, tenant, action, resource, result, reason,
timestamp, trace ID and policy version. Summaries are **allowlisted**: only
identifiers, counts, codes and versions may be recorded — never raw
measurements, free text, prompts, image bytes or pattern geometry. A summary
with an unknown key or a non-scalar value is a programming error and raises.
"""

from __future__ import annotations

import json
import logging
import re
import uuid
from typing import Any, Literal

import psycopg

from .tracing import current_trace_id

POLICY_VERSION = "authz-matrix/0.1+audit/0.1"
log = logging.getLogger("pattern_api.audit")
Result = Literal["success", "denied", "failed"]

# Keys that may appear in a summary, with the value kinds they may hold.
ALLOWED_SUMMARY_KEYS: dict[str, tuple[type, ...]] = {
    "artifact_sha256": (str,),
    "parent_revision_id": (str, type(None)),
    "branch": (bool,),
    "resolves": (list,),
    "from": (str,),
    "to": (str,),
    "garment_family": (str,),
    "count": (int,),
    "decision": (str,),
    "provider": (str, type(None)),
    "model": (str, type(None)),
    "template": (str, type(None)),
    "prompt_version": (str, type(None)),
    "call_id": (str, type(None)),
    "input_sha256": (str, type(None)),
    "data_classes": (list,),
    "redactions": (dict,),
    "status": (str,),
    "plan_id": (str, type(None)),
    "block_revision_id": (str, type(None)),
    "module2_valid": (bool, type(None)),
    "evidence_count": (int,),
    "production_candidate": (bool,),
    "head": (str, type(None)),
    "action_requested": (str,),
    # SPIKE-003 drafting: which draft produced which package (identifiers/digests only).
    "draft_id": (str,),
    "draft_version": (int,),
    "package_sha256": (str,),
}
_SAFE_TEXT = re.compile(r"^[A-Za-z0-9_.:@/+\-]{0,128}$")


class AuditPrivacyError(ValueError):
    """A summary tried to record something that is not an identifier, count or code."""


def check_summary(summary: dict[str, Any]) -> dict[str, Any]:
    for k, v in summary.items():
        kinds = ALLOWED_SUMMARY_KEYS.get(k)
        if kinds is None:
            raise AuditPrivacyError(f"summary key '{k}' is not allowlisted")
        if not isinstance(v, kinds) or isinstance(v, float):
            raise AuditPrivacyError(f"summary key '{k}' has a disallowed value type")
        items = v if isinstance(v, list) else list(v.values()) if isinstance(v, dict) else [v]
        for item in items:
            if isinstance(item, float) or (isinstance(item, str) and not _SAFE_TEXT.match(item)):
                raise AuditPrivacyError(f"summary key '{k}' holds free text or a measurement")
        if isinstance(v, dict) and not all(isinstance(x, str) and _SAFE_TEXT.match(x) for x in v):
            raise AuditPrivacyError(f"summary key '{k}' has unsafe map keys")
    return summary


def record(
    conn: psycopg.Connection[dict[str, object]],
    *,
    tenant_id: uuid.UUID,
    actor_id: uuid.UUID,
    action: str,
    aggregate_type: str,
    aggregate_id: uuid.UUID,
    summary: dict[str, Any] | None = None,
    result: Result = "success",
    reason: str | None = None,
) -> uuid.UUID:
    """Append one audit event inside the caller's transaction."""
    event_id = uuid.uuid4()
    conn.execute(
        "INSERT INTO pattern.audit_events (tenant_id, audit_event_id, actor_id, action, aggregate_type,"
        " aggregate_id, trace_id, summary, result, reason, policy_version)"
        " VALUES (%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s)",
        (
            tenant_id,
            event_id,
            actor_id,
            action,
            aggregate_type,
            aggregate_id,
            current_trace_id(),
            json.dumps(check_summary(summary or {})),
            result,
            None if reason is None else reason[:500],
            POLICY_VERSION,
        ),
    )
    return event_id


def record_outside(db: Any, **kw: Any) -> None:
    """Record in its own transaction (used before raising a refusal, whose
    request transaction would roll back). Failures to audit never mask the refusal."""
    if db is None:
        return
    try:
        with db.tenant_tx(kw["tenant_id"], kw["actor_id"]) as conn:
            record(conn, **kw)
    except psycopg.Error as e:  # pragma: no cover - database outage path
        log.error("audit write failed for %s: %s", kw.get("action"), type(e).__name__)
