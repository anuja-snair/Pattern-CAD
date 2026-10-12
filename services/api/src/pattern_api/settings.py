"""Runtime settings read from the environment (no secrets have defaults)."""

from __future__ import annotations

import os
import uuid
from dataclasses import dataclass
from datetime import date
from enum import StrEnum


class AuthMode(StrEnum):
    # Fail closed: tenant-scoped endpoints refuse every request.
    NONE = "none"
    # Development/test only: tenant and actor from X-Tenant-Id / X-Actor-Id headers.
    # Replaced by OIDC (P1-031). Refused when environment == "production".
    DEV_HEADER = "dev_header"
    # OIDC Authorization Code + PKCE (public clients); API validates bearer access tokens.
    OIDC = "oidc"


@dataclass(frozen=True)
class Settings:
    environment: str = "development"
    auth_mode: AuthMode = AuthMode.NONE
    max_request_bytes: int = 1_048_576
    # PostgreSQL DSN; the login role must be able to SET ROLE pattern_app.
    database_url: str = ""
    oidc_issuer: str = ""
    oidc_audience: str = ""
    # JWKS document (JSON text). Production deployments load it from the issuer's
    # jwks_uri via configuration management; the API never fetches keys per request.
    oidc_jwks_json: str = ""
    # Allowed clock skew and maximum accepted token lifetime (seconds).
    oidc_leeway_s: int = 30
    oidc_max_token_age_s: int = 3600
    # Content-addressed artifact store root (filesystem implementation, P1-034).
    artifact_store_dir: str = ""
    # Path to the `pattern-kernel` binary (crates/cli) used to verify packages.
    kernel_cli: str = ""
    max_artifact_bytes: int = 64 * 1_048_576
    kernel_timeout_s: float = 30.0
    # Assistant: "disabled" (default; manual entry only) or "mock" (deterministic mock provider).
    # Real providers are added behind the same gateway after evaluation (M3-010).
    ai_mode: str = "disabled"
    # Directory with measurement_registry.json and style_registry.json (Module 2 registries).
    registry_dir: str = ""
    # Evaluation installs only (localhost, dev_header identity): the single organisation the
    # web UI acts in, published at GET /v1/evaluation/identity. Empty everywhere else.
    evaluation_tenant_id: str = ""
    # Garment drafts catalogue (SPIKE-003): directory of */garment.json + draft files.
    drafts_dir: str = ""
    # Requests to the garment-intake endpoint may carry an image (≤ 5 MB, base64).
    max_intake_bytes: int = 8 * 1_048_576
    # Tests only: fixed "today" for rights effective-date filtering.
    today_override: date | None = None

    @staticmethod
    def from_env() -> Settings:
        s = Settings(
            environment=os.environ.get("PATTERN_API_ENV", "development"),
            auth_mode=AuthMode(os.environ.get("PATTERN_API_AUTH_MODE", AuthMode.NONE.value)),
            max_request_bytes=int(os.environ.get("PATTERN_API_MAX_REQUEST_BYTES", "1048576")),
            database_url=os.environ.get("PATTERN_DATABASE_URL", ""),
            oidc_issuer=os.environ.get("PATTERN_OIDC_ISSUER", ""),
            oidc_audience=os.environ.get("PATTERN_OIDC_AUDIENCE", ""),
            oidc_jwks_json=_read_optional(os.environ.get("PATTERN_OIDC_JWKS_FILE")),
            artifact_store_dir=os.environ.get("PATTERN_ARTIFACT_STORE_DIR", ""),
            kernel_cli=os.environ.get("PATTERN_KERNEL_CLI", ""),
            max_artifact_bytes=int(os.environ.get("PATTERN_MAX_ARTIFACT_BYTES", str(64 * 1_048_576))),
            ai_mode=os.environ.get("PATTERN_AI_MODE", "disabled"),
            registry_dir=os.environ.get("PATTERN_REGISTRY_DIR", ""),
            drafts_dir=os.environ.get("PATTERN_DRAFTS_DIR", ""),
            evaluation_tenant_id=os.environ.get("PATTERN_EVALUATION_TENANT_ID", ""),
        )
        s.check()
        return s

    def check(self) -> None:
        if self.environment == "production" and self.auth_mode is AuthMode.DEV_HEADER:
            raise ValueError("dev_header auth mode is forbidden in production")
        if self.max_request_bytes <= 0:
            raise ValueError("max_request_bytes must be positive")
        if not (0 < self.max_artifact_bytes <= 256 * 1_048_576):
            raise ValueError("max_artifact_bytes must be in (0, 256 MiB] (kernel reader budget)")
        if self.evaluation_tenant_id and (
            self.environment != "evaluation" or self.auth_mode is not AuthMode.DEV_HEADER
        ):
            raise ValueError("evaluation_tenant_id is only allowed in evaluation installs with dev_header identity")
        if self.evaluation_tenant_id:
            try:
                uuid.UUID(self.evaluation_tenant_id)
            except ValueError:
                raise ValueError("evaluation_tenant_id must be a UUID") from None
        if self.ai_mode not in ("disabled", "mock"):
            raise ValueError("ai_mode must be 'disabled' or 'mock'")
        if self.environment == "production" and self.today_override is not None:
            raise ValueError("today_override is for tests only")
        if self.auth_mode is AuthMode.OIDC:
            if not (self.oidc_issuer.startswith("https://") or self.environment != "production"):
                raise ValueError("OIDC issuer must be https in production")
            if not (self.oidc_issuer and self.oidc_audience and self.oidc_jwks_json):
                raise ValueError("OIDC mode needs issuer, audience and JWKS")
            if not (0 <= self.oidc_leeway_s <= 120 and 60 <= self.oidc_max_token_age_s <= 86_400):
                raise ValueError("OIDC leeway/max token age out of bounds")


def _read_optional(path: str | None) -> str:
    if not path:
        return ""
    with open(path, encoding="utf-8") as fh:
        return fh.read()
