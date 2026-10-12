# syntax=docker/dockerfile:1.7
# Pattern CAD control-plane API image (P1-054/P1-055).
# Stage 1 builds the pinned Rust kernel CLI (package verification, plan checks);
# stage 2 is the Python API with only runtime dependencies. Non-root, no compilers.

FROM rust:1.97.1-slim AS kernel
WORKDIR /src
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
COPY crates crates
COPY fixtures fixtures
COPY packages/command_registry/src/commands.ts packages/command_registry/src/commands.ts
COPY apps/desktop/src-tauri apps/desktop/src-tauri
RUN cargo build --release --locked -p pattern_cli \
 && install -m 0755 target/release/pattern-kernel /usr/local/bin/pattern-kernel

FROM python:3.13.15-slim AS api
COPY --from=ghcr.io/astral-sh/uv:0.11.32 /uv /usr/local/bin/uv
ENV UV_LINK_MODE=copy UV_PYTHON_DOWNLOADS=never UV_PROJECT_ENVIRONMENT=/app/.venv \
    PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
WORKDIR /app
COPY pyproject.toml uv.lock .python-version ./
COPY services/api services/api
COPY services/ai-orchestrator services/ai-orchestrator
RUN uv sync --frozen --no-dev --package pattern-api --no-editable \
 && rm /usr/local/bin/uv
COPY migrations migrations
COPY tools/db/migrate.py tools/db/migrate.py
COPY contracts/json-schema contracts/json-schema
COPY fixtures/mock_trouser/measurement_registry.json fixtures/mock_trouser/style_registry.json fixtures/registry/
# Garment drafts catalogue (SPIKE-003): data, internal prototypes, production-blocked.
COPY fixtures/drafts fixtures/drafts
COPY --from=kernel /usr/local/bin/pattern-kernel /usr/local/bin/pattern-kernel
RUN useradd --system --uid 10001 --home /app pattern \
 && mkdir -p /data/artifacts && chown pattern /data/artifacts
ENV PATH=/app/.venv/bin:$PATH \
    PATTERN_APP_ROOT=/app \
    PATTERN_CONTRACTS_DIR=/app/contracts/json-schema \
    PATTERN_KERNEL_CLI=/usr/local/bin/pattern-kernel \
    PATTERN_ARTIFACT_STORE_DIR=/data/artifacts \
    PATTERN_REGISTRY_DIR=/app/fixtures/registry \
    PATTERN_DRAFTS_DIR=/app/fixtures/drafts
USER pattern
EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --retries=12 \
  CMD python -c "import urllib.request,sys; sys.exit(0 if urllib.request.urlopen('http://127.0.0.1:8000/health').status==200 else 1)"
CMD ["uvicorn", "pattern_api.app:create_app", "--factory", "--host", "0.0.0.0", "--port", "8000", "--proxy-headers"]
