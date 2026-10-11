"""Provider interface and the deterministic mock (M3-010, M3-120 Sprint A).

Product state never lives in a provider conversation object: a request is a
self-contained, redacted, structured message and the reply is plain text that
the gateway parses strictly.
"""

from __future__ import annotations

import json
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Any, Protocol

from .canonical import canonical, sha256_of


@dataclass(frozen=True)
class ProviderInfo:
    provider: str
    model: str
    model_version: str
    deployment: str
    region: str
    retention: str  # "none" | "provider_default"
    modalities: frozenset[str] = frozenset({"text"})
    supports_schema: bool = True
    supports_seed: bool = True
    cost_per_1k_input: float = 0.0
    cost_per_1k_output: float = 0.0


@dataclass(frozen=True)
class ProviderRequest:
    task: str
    system: str
    instructions: str
    output_schema: dict[str, Any]
    payload: dict[str, Any]
    temperature: float = 0.0
    seed: int | None = 0
    repair_feedback: tuple[str, ...] = ()
    timeout_s: float = 30.0


@dataclass(frozen=True)
class Completion:
    text: str
    input_tokens: int
    output_tokens: int


class ProviderError(Exception):
    """Transport/outage/refusal: the gateway may fall back to another provider."""


class Provider(Protocol):
    info: ProviderInfo

    def complete(self, request: ProviderRequest) -> Completion: ...


def _tokens(text: str) -> int:
    return max(1, len(text) // 4)


Handler = Callable[[ProviderRequest], Any]


@dataclass
class MockProvider:
    """Deterministic provider for tests, offline development and evaluation baselines.

    ``handlers`` map a task to a pure function of the request; the reply is the
    canonical JSON of its result (or the string itself if it returns ``str``).
    Identical requests always yield identical replies. ``script`` overrides the
    handler with a fixed sequence of replies (to exercise repair/fallback).
    """

    info: ProviderInfo = field(
        default_factory=lambda: ProviderInfo("mock", "deterministic-mock", "0.1", "local", "local", "none")
    )
    handlers: dict[str, Handler] = field(default_factory=dict)
    script: list[str | Exception] = field(default_factory=list)
    calls: list[str] = field(default_factory=list)  # request hashes, for assertions

    def complete(self, request: ProviderRequest) -> Completion:
        body = {
            "task": request.task,
            "payload": request.payload,
            "repair": list(request.repair_feedback),
            "seed": request.seed,
        }
        self.calls.append(sha256_of(body))
        prompt_text = request.system + request.instructions + canonical(request.payload)
        if self.script:
            item = self.script.pop(0)
            if isinstance(item, Exception):
                raise item
            return Completion(item, _tokens(prompt_text), _tokens(item))
        handler = self.handlers.get(request.task)
        if handler is None:
            raise ProviderError(f"mock has no handler for task '{request.task}'")
        result = handler(request)
        text = result if isinstance(result, str) else json.dumps(result, sort_keys=True)
        return Completion(text, _tokens(prompt_text), _tokens(text))
