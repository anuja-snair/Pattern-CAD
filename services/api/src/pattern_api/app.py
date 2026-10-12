"""Application factory."""

from __future__ import annotations

import re
from collections.abc import Awaitable, Callable

from fastapi import FastAPI, Request
from starlette.responses import Response

from . import API_VERSION, __version__
from .auth import TokenVerifier
from .db import Database
from .db_directory import DbDirectory
from .errors import error_response, install_error_handlers
from .kernel import KernelVerifier
from .membership import InMemoryDirectory, MembershipDirectory
from .routers import artifacts, assistant, audit_log, context, evaluation, garments, health, projects, sync
from .settings import AuthMode, Settings
from .storage import FilesystemObjectStore, ObjectStore
from .tracing import trace_middleware

# Routes that accept a whole .pattx package as the request body.
GARMENT_INTAKE_PATH = re.compile(r"^/v1/projects/[0-9a-fA-F-]{36}/assistant/garment-intake$")
PACKAGE_UPLOAD_PATHS = re.compile(r"^/v1/(projects/[0-9a-fA-F-]{36}/revisions|sync/projects/[0-9a-fA-F-]{36}/push)$")


def create_app(
    settings: Settings | None = None,
    membership_directory: MembershipDirectory | None = None,
    object_store: ObjectStore | None = None,
) -> FastAPI:
    settings = settings or Settings.from_env()
    settings.check()
    app = FastAPI(
        title="Pattern CAD Control Plane",
        version=f"{__version__}+api.{API_VERSION}",
        docs_url=None if settings.environment == "production" else "/docs",
        redoc_url=None,
    )
    app.state.settings = settings
    app.state.db = Database(settings.database_url) if settings.database_url else None
    app.state.membership_directory = membership_directory or (
        DbDirectory(app.state.db) if app.state.db is not None else InMemoryDirectory()
    )
    app.state.token_verifier = (
        TokenVerifier(
            settings.oidc_issuer,
            settings.oidc_audience,
            settings.oidc_jwks_json,
            settings.oidc_leeway_s,
            settings.oidc_max_token_age_s,
        )
        if settings.auth_mode is AuthMode.OIDC
        else None
    )

    app.state.object_store = object_store or (
        FilesystemObjectStore(settings.artifact_store_dir) if settings.artifact_store_dir else None
    )
    app.state.registries = assistant.Registries(settings.registry_dir) if settings.registry_dir else None
    app.state.kernel_verifier = (
        KernelVerifier(settings.kernel_cli, settings.kernel_timeout_s) if settings.kernel_cli else None
    )

    @app.middleware("http")
    async def limit_body(request: Request, call_next: Callable[[Request], Awaitable[Response]]) -> Response:
        length = request.headers.get("content-length")
        cap = (
            settings.max_artifact_bytes
            if request.method == "POST" and PACKAGE_UPLOAD_PATHS.match(request.url.path)
            else settings.max_intake_bytes
            if request.method == "POST" and GARMENT_INTAKE_PATH.match(request.url.path)
            else settings.max_request_bytes
        )
        if length is not None and (not length.isdigit() or int(length) > cap):
            return error_response(413, "payload_too_large", "Request body exceeds the allowed size.")
        return await call_next(request)

    # Registered last so it runs first (outermost) and every response carries a trace id.
    app.middleware("http")(trace_middleware)
    install_error_handlers(app)
    app.include_router(health.router)
    app.include_router(context.router)
    app.include_router(projects.router)
    app.include_router(artifacts.router)
    app.include_router(assistant.router)
    app.include_router(garments.router)
    app.include_router(evaluation.router)
    app.include_router(audit_log.router)
    app.include_router(sync.router)
    return app
