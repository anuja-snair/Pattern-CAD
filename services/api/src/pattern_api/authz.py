"""Role and action authorization matrix (P1-032; M4-020).

The matrix is data, exported to ``contracts/authz/role-action-matrix.json`` and
checked for drift in CI. It is a *candidate* policy awaiting Product Owner and
security review (D-0013); it never grants production approval on its own —
the approval workflow adds state, separation-of-duties and synthetic checks.
"""

from __future__ import annotations

import json
from collections.abc import Callable
from enum import StrEnum
from typing import Annotated

from fastapi import Depends, Request

from .errors import ApiError
from .tenancy import Tenant, TenantContext, require_tenant


class Role(StrEnum):
    TENANT_ADMIN = "tenant_admin"
    PATTERN_SME = "pattern_sme"
    PATTERN_MAKER = "pattern_maker"
    MEASUREMENT_OPERATOR = "measurement_operator"
    PRODUCTION_OPERATOR = "production_operator"
    VIEWER = "viewer"
    SERVICE_INTEGRATION = "service_integration"


class Action(StrEnum):
    PROJECT_VIEW = "project.view"
    PROJECT_CREATE = "project.create"
    PROJECT_EDIT_METADATA = "project.edit_metadata"
    REVISION_UPLOAD = "revision.upload"
    REVISION_SUBMIT = "revision.submit"
    REVISION_APPROVE = "revision.approve"
    REVISION_REJECT = "revision.reject"
    REVISION_PRODUCTION_RELEASE = "revision.production_release"
    BODY_PROFILE_CREATE = "body_profile.create"
    BODY_PROFILE_VIEW_SENSITIVE = "body_profile.view_sensitive"
    STYLE_SPEC_EDIT = "style_spec.edit"
    GENERATION_RUN = "generation.run"
    EXPORT_DXF = "export.dxf"
    CATALOGUE_MANAGE = "catalogue.manage"
    KNOWLEDGE_PUBLISH = "knowledge.publish"
    FIT_CASE_PROMOTE = "fit_case.promote"
    AUDIT_VIEW = "audit.view"
    MEMBERSHIP_MANAGE = "membership.manage"
    SYNC_REVISIONS = "sync.revisions"


A = Action
MATRIX: dict[Role, frozenset[Action]] = {
    Role.TENANT_ADMIN: frozenset(
        {
            A.PROJECT_VIEW,
            A.PROJECT_CREATE,
            A.PROJECT_EDIT_METADATA,
            A.AUDIT_VIEW,
            A.MEMBERSHIP_MANAGE,
        }
    ),
    Role.PATTERN_SME: frozenset(
        {
            A.PROJECT_VIEW,
            A.REVISION_APPROVE,
            A.REVISION_REJECT,
            A.REVISION_PRODUCTION_RELEASE,
            A.BODY_PROFILE_VIEW_SENSITIVE,
            A.CATALOGUE_MANAGE,
            A.KNOWLEDGE_PUBLISH,
            A.FIT_CASE_PROMOTE,
            A.AUDIT_VIEW,
        }
    ),
    Role.PATTERN_MAKER: frozenset(
        {
            A.PROJECT_VIEW,
            A.PROJECT_CREATE,
            A.PROJECT_EDIT_METADATA,
            A.REVISION_UPLOAD,
            A.REVISION_SUBMIT,
            A.BODY_PROFILE_VIEW_SENSITIVE,
            A.STYLE_SPEC_EDIT,
            A.GENERATION_RUN,
            A.SYNC_REVISIONS,
        }
    ),
    Role.MEASUREMENT_OPERATOR: frozenset(
        {A.PROJECT_VIEW, A.BODY_PROFILE_CREATE, A.BODY_PROFILE_VIEW_SENSITIVE, A.STYLE_SPEC_EDIT}
    ),
    Role.PRODUCTION_OPERATOR: frozenset({A.PROJECT_VIEW, A.EXPORT_DXF}),
    Role.VIEWER: frozenset({A.PROJECT_VIEW}),
    Role.SERVICE_INTEGRATION: frozenset({A.PROJECT_VIEW, A.SYNC_REVISIONS}),
}

# Never grantable to these roles regardless of future matrix edits (defence in depth).
FORBIDDEN: dict[Role, frozenset[Action]] = {
    Role.SERVICE_INTEGRATION: frozenset(
        {A.REVISION_APPROVE, A.REVISION_PRODUCTION_RELEASE, A.MEMBERSHIP_MANAGE, A.FIT_CASE_PROMOTE}
    ),
    Role.VIEWER: frozenset(a for a in Action if a is not A.PROJECT_VIEW),
}
# Only the Pattern SME role may approve or release (MOI §4.5).
SME_ONLY = frozenset({A.REVISION_APPROVE, A.REVISION_PRODUCTION_RELEASE, A.FIT_CASE_PROMOTE})


def check_matrix() -> None:
    for role, actions in MATRIX.items():
        bad = actions & FORBIDDEN.get(role, frozenset())
        if bad:
            raise AssertionError(f"{role} granted forbidden actions {sorted(bad)}")
        if role is not Role.PATTERN_SME and actions & SME_ONLY:
            raise AssertionError(f"{role} granted SME-only actions")


check_matrix()


def allowed(roles: frozenset[str], action: Action) -> bool:
    for r in roles:
        try:
            role = Role(r)
        except ValueError:
            continue  # unknown roles grant nothing
        if action in MATRIX[role]:
            return True
    return False


def require(action: Action) -> Callable[..., TenantContext]:
    """FastAPI dependency factory: tenant context that may perform ``action``."""

    def dep(request: Request, ctx: Annotated[TenantContext, Depends(require_tenant)]) -> TenantContext:
        if not allowed(ctx.roles, action):
            from . import audit  # noqa: PLC0415 - avoid import cycle at module load

            audit.record_outside(
                getattr(request.app.state, "db", None),
                tenant_id=ctx.tenant_id,
                actor_id=ctx.actor_id,
                action=f"authz.{action.value}",
                aggregate_type="tenant",
                aggregate_id=ctx.tenant_id,
                summary={"action_requested": action.value},
                result="denied",
                reason="forbidden_action",
            )
            raise ApiError(403, "forbidden_action", f"Your role does not permit '{action.value}'.")
        return ctx

    return dep


def matrix_document() -> str:
    doc = {
        "schema_version": "role-action-matrix/0.1",
        "status": "candidate — awaiting Product Owner and security review (D-0013)",
        "roles": {r.value: sorted(a.value for a in MATRIX[r]) for r in Role},
        "sme_only": sorted(a.value for a in SME_ONLY),
    }
    return json.dumps(doc, indent=2, sort_keys=True) + "\n"


__all__ = ["Action", "Role", "Tenant", "allowed", "matrix_document", "require"]
