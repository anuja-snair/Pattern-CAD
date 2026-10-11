"""Stable error contract (Phase 1 'API conventions'; M4-050).

Every error response body is::

    {"code": str, "message": str, "trace_id": str, "field_errors": [...]?}

Messages are safe for display: no stack traces, storage paths, secrets or other
tenants' identifiers.
"""

from __future__ import annotations

import logging
from typing import Any

from fastapi import FastAPI, Request
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse
from pydantic import BaseModel, Field
from starlette.exceptions import HTTPException as StarletteHTTPException

from .tracing import current_trace_id

log = logging.getLogger("pattern_api.errors")


class FieldError(BaseModel):
    field: str = Field(description="Dotted path of the offending field")
    code: str
    message: str


class ErrorBody(BaseModel):
    code: str = Field(pattern=r"^[a-z][a-z0-9_]{2,63}$")
    message: str
    trace_id: str
    field_errors: list[FieldError] | None = None


class ApiError(Exception):
    """Raise from handlers/dependencies to produce a typed error response."""

    def __init__(
        self,
        status_code: int,
        code: str,
        message: str,
        field_errors: list[FieldError] | None = None,
    ) -> None:
        super().__init__(message)
        self.status_code = status_code
        self.code = code
        self.message = message
        self.field_errors = field_errors


_STATUS_CODES = {
    400: "bad_request",
    401: "unauthenticated",
    403: "forbidden",
    404: "not_found",
    405: "method_not_allowed",
    409: "conflict",
    413: "payload_too_large",
    415: "unsupported_media_type",
    422: "validation_failed",
    428: "precondition_required",
    429: "rate_limited",
}


def _response(status: int, body: ErrorBody) -> JSONResponse:
    headers = {"X-Trace-Id": body.trace_id}
    if status == 401:
        headers["WWW-Authenticate"] = 'Bearer error="invalid_token"'
    return JSONResponse(
        status_code=status,
        content=body.model_dump(exclude_none=True),
        headers=headers,
    )


def error_response(status: int, code: str, message: str) -> JSONResponse:
    """Build an error response outside the exception-handler path (e.g. middleware)."""
    return _response(status, ErrorBody(code=code, message=message, trace_id=current_trace_id()))


def install_error_handlers(app: FastAPI) -> None:
    @app.exception_handler(ApiError)
    async def _api_error(_: Request, exc: ApiError) -> JSONResponse:
        return _response(
            exc.status_code,
            ErrorBody(
                code=exc.code,
                message=exc.message,
                trace_id=current_trace_id(),
                field_errors=exc.field_errors,
            ),
        )

    @app.exception_handler(RequestValidationError)
    async def _validation(_: Request, exc: RequestValidationError) -> JSONResponse:
        fields = [
            FieldError(
                field=".".join(str(p) for p in err.get("loc", ())),
                code=str(err.get("type", "invalid")),
                # Pydantic messages describe the rule, never echo the input value.
                message=str(err.get("msg", "invalid value")),
            )
            for err in exc.errors()
        ]
        return _response(
            422,
            ErrorBody(
                code="validation_failed",
                message="Request validation failed.",
                trace_id=current_trace_id(),
                field_errors=fields,
            ),
        )

    @app.exception_handler(StarletteHTTPException)
    async def _http(_: Request, exc: StarletteHTTPException) -> JSONResponse:
        code = _STATUS_CODES.get(exc.status_code, "http_error")
        message = exc.detail if isinstance(exc.detail, str) else "Request failed."
        return _response(
            exc.status_code,
            ErrorBody(code=code, message=message, trace_id=current_trace_id()),
        )

    @app.exception_handler(Exception)
    async def _unhandled(_: Request, exc: Exception) -> JSONResponse:
        trace_id = current_trace_id()
        # Log type only; exception text may contain sensitive values.
        log.error("unhandled_error trace_id=%s type=%s", trace_id, type(exc).__name__)
        return _response(
            500,
            ErrorBody(
                code="internal_error",
                message="An internal error occurred.",
                trace_id=trace_id,
            ),
        )


ERROR_RESPONSES: dict[int | str, dict[str, Any]] = {
    status: {"model": ErrorBody, "description": code}
    for status, code in {
        400: "bad_request",
        401: "unauthenticated",
        422: "validation_failed",
    }.items()
}
