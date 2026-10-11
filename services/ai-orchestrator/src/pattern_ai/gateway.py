"""Provider-neutral AI gateway (P1-036; M3-010, M3-070, M3-080, M4-090).

One call = policy check → redaction → provider attempt(s) → strict parse →
schema validation → domain check → bounded repair → fallback. Every call yields
a ``GatewayRecord`` describing *what happened* (provider, versions, hashes,
latency, tokens, cost, outcome, redactions) without copying the content.

Outcome status is ``validated``, ``needs_clarification`` or ``rejected`` —
never ``production_ready`` (M3-080).
"""

from __future__ import annotations

import time
import uuid
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from enum import StrEnum
from typing import Any

from .canonical import StrictJSONError, parse_strict, sha256_of
from .prompts import SYSTEM_POLICY, SYSTEM_POLICY_VERSION, PromptTemplate
from .providers import Provider, ProviderError, ProviderRequest
from .redaction import redact
from .schemas import errors as schema_errors


class Status(StrEnum):
    VALIDATED = "validated"
    NEEDS_CLARIFICATION = "needs_clarification"
    REJECTED = "rejected"


@dataclass(frozen=True)
class TenantAiPolicy:
    """Tenant-level controls (M4-090). External AI can be switched off entirely."""

    ai_enabled: bool
    allowed_providers: frozenset[str]
    allowed_regions: frozenset[str] = frozenset({"local"})
    require_no_retention: bool = True
    image_consent: bool = False
    max_cost_per_call: float = 1.0


@dataclass(frozen=True)
class Attempt:
    provider: str
    model: str
    model_version: str
    deployment: str
    outcome: str  # ok | provider_error | invalid_json | schema_invalid | domain_invalid
    errors: tuple[str, ...]
    latency_ms: int
    input_tokens: int
    output_tokens: int
    cost: float


@dataclass(frozen=True)
class GatewayRecord:
    call_id: str
    tenant_id: str
    task: str
    template: str
    template_sha256: str
    system_policy_version: str
    output_schema_id: str
    modalities: tuple[str, ...]
    temperature: float
    seed: int | None
    input_sha256: str
    redactions: dict[str, int]
    attempts: tuple[Attempt, ...]
    status: Status
    reason: str
    total_cost: float
    data_classes: tuple[str, ...]


@dataclass(frozen=True)
class GatewayResult:
    status: Status
    output: Any | None
    record: GatewayRecord
    errors: tuple[str, ...] = ()


# Domain check: returns (errors, needs_clarification). Errors trigger repair.
DomainCheck = Callable[[Any], tuple[list[str], bool]]


@dataclass
class Gateway:
    providers: Sequence[Provider]  # primary first, then approved fallbacks
    max_repairs: int = 1
    timeout_s: float = 30.0
    records: list[GatewayRecord] = field(default_factory=list)

    def run(
        self,
        *,
        tenant_id: uuid.UUID,
        policy: TenantAiPolicy,
        template: PromptTemplate,
        output_schema: dict[str, Any],
        payload: dict[str, Any],
        modalities: tuple[str, ...] = ("text",),
        data_classes: tuple[str, ...] = (),
        domain_check: DomainCheck | None = None,
        temperature: float = 0.0,
        seed: int | None = 0,
    ) -> GatewayResult:
        redacted, redactions = redact(payload)
        attempts: list[Attempt] = []
        base = dict(
            call_id=str(uuid.uuid4()),
            tenant_id=str(tenant_id),
            task=template.task,
            template=template.ref,
            template_sha256=template.sha256,
            system_policy_version=SYSTEM_POLICY_VERSION,
            output_schema_id=template.output_schema_id,
            modalities=tuple(modalities),
            temperature=temperature,
            seed=seed,
            input_sha256=sha256_of(redacted),
            redactions=redactions,
            data_classes=tuple(sorted(data_classes)),
        )

        def finish(status: Status, reason: str, output: Any = None, errs: Sequence[str] = ()) -> GatewayResult:
            rec = GatewayRecord(
                **base,  # type: ignore[arg-type]
                attempts=tuple(attempts),
                status=status,
                reason=reason,
                total_cost=round(sum(a.cost for a in attempts), 6),
            )
            self.records.append(rec)
            return GatewayResult(status, output, rec, tuple(errs))

        if not policy.ai_enabled:
            return finish(Status.REJECTED, "ai_disabled_for_tenant")
        if "image" in modalities and not policy.image_consent:
            return finish(Status.REJECTED, "image_consent_missing")
        eligible = [
            p
            for p in self.providers
            if p.info.provider in policy.allowed_providers
            and p.info.region in policy.allowed_regions
            and (not policy.require_no_retention or p.info.retention == "none")
            and set(modalities) <= p.info.modalities
        ]
        if not eligible:
            return finish(Status.REJECTED, "no_permitted_provider")

        last_errors: list[str] = []
        for provider in eligible:
            feedback: tuple[str, ...] = ()
            for _ in range(1 + self.max_repairs):
                if sum(a.cost for a in attempts) >= policy.max_cost_per_call:
                    return finish(Status.REJECTED, "cost_limit_reached", errs=last_errors)
                req = ProviderRequest(
                    task=template.task,
                    system=SYSTEM_POLICY,
                    instructions=template.instructions,
                    output_schema=output_schema,
                    payload=redacted,
                    temperature=temperature,
                    seed=seed if provider.info.supports_seed else None,
                    repair_feedback=feedback,
                    timeout_s=self.timeout_s,
                )
                info = provider.info
                t0 = time.monotonic()
                try:
                    c = provider.complete(req)
                except ProviderError as e:
                    attempts.append(
                        Attempt(
                            info.provider,
                            info.model,
                            info.model_version,
                            info.deployment,
                            "provider_error",
                            (type(e).__name__,),
                            int((time.monotonic() - t0) * 1000),
                            0,
                            0,
                            0.0,
                        )
                    )
                    last_errors = ["provider unavailable"]
                    break  # outage: go to the next approved provider
                cost = c.input_tokens / 1000 * info.cost_per_1k_input + c.output_tokens / 1000 * info.cost_per_1k_output
                ms = int((time.monotonic() - t0) * 1000)

                def record(
                    outcome: str,
                    errs: Sequence[str],
                    info: Any = info,
                    ms: int = ms,
                    c: Any = c,
                    cost: float = cost,
                ) -> None:
                    attempts.append(
                        Attempt(
                            info.provider,
                            info.model,
                            info.model_version,
                            info.deployment,
                            outcome,
                            tuple(errs),
                            ms,
                            c.input_tokens,
                            c.output_tokens,
                            round(cost, 6),
                        )
                    )

                try:
                    value = parse_strict(c.text)
                except StrictJSONError as e:
                    last_errors = [str(e)]
                    record("invalid_json", last_errors)
                    feedback = tuple(last_errors)
                    continue
                errs = schema_errors(output_schema, value)
                if errs:
                    last_errors = errs
                    record("schema_invalid", errs)
                    feedback = tuple(errs)
                    continue
                clarify = False
                if domain_check is not None:
                    derrs, clarify = domain_check(value)
                    if derrs:
                        last_errors = derrs
                        record("domain_invalid", derrs)
                        feedback = tuple(derrs)
                        continue
                record("ok", ())
                if clarify:
                    return finish(Status.NEEDS_CLARIFICATION, "missing_or_conflicting_information", value)
                return finish(Status.VALIDATED, "ok", value)
        # Never silently coerce: the caller asks the user or stops safely (M3-080.4-5).
        return finish(Status.REJECTED, "no_valid_output", errs=last_errors)
