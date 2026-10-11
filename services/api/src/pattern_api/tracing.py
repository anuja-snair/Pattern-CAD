"""Per-request trace identifiers.

An incoming ``X-Request-Id`` is honoured only if it is a short opaque token
(prevents log injection); otherwise a fresh random ID is generated.
"""

from __future__ import annotations

import re
import uuid
from collections.abc import Awaitable, Callable
from contextvars import ContextVar

from starlette.requests import Request
from starlette.responses import Response

_trace_id: ContextVar[str] = ContextVar("trace_id", default="")
_SAFE = re.compile(r"^[A-Za-z0-9-]{8,64}$")


def current_trace_id() -> str:
    value = _trace_id.get()
    return value or uuid.uuid4().hex


async def trace_middleware(
    request: Request, call_next: Callable[[Request], Awaitable[Response]]
) -> Response:
    incoming = request.headers.get("x-request-id", "")
    trace_id = incoming if _SAFE.match(incoming) else uuid.uuid4().hex
    token = _trace_id.set(trace_id)
    try:
        response = await call_next(request)
    finally:
        _trace_id.reset(token)
    response.headers["X-Trace-Id"] = trace_id
    return response
