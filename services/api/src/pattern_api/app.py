"""Application factory."""

from __future__ import annotations

from collections.abc import Awaitable, Callable

from fastapi import FastAPI, Request
from starlette.responses import Response

from . import API_VERSION, __version__
from .errors import error_response, install_error_handlers
from .routers import context, health
from .settings import Settings
from .tracing import trace_middleware


def create_app(settings: Settings | None = None) -> FastAPI:
    settings = settings or Settings.from_env()
    settings.check()
    app = FastAPI(
        title="Pattern CAD Control Plane",
        version=f"{__version__}+api.{API_VERSION}",
        docs_url=None if settings.environment == "production" else "/docs",
        redoc_url=None,
    )
    app.state.settings = settings

    @app.middleware("http")
    async def limit_body(
        request: Request, call_next: Callable[[Request], Awaitable[Response]]
    ) -> Response:
        length = request.headers.get("content-length")
        if length is not None and (
            not length.isdigit() or int(length) > settings.max_request_bytes
        ):
            return error_response(
                413, "payload_too_large", "Request body exceeds the allowed size."
            )
        return await call_next(request)

    # Registered last so it runs first (outermost) and every response carries a trace id.
    app.middleware("http")(trace_middleware)
    install_error_handlers(app)
    app.include_router(health.router)
    app.include_router(context.router)
    return app
