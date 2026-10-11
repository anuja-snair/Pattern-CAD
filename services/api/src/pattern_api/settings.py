"""Runtime settings read from the environment (no secrets have defaults)."""

from __future__ import annotations

import os
from dataclasses import dataclass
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
        )
        s.check()
        return s

    def check(self) -> None:
        if self.environment == "production" and self.auth_mode is AuthMode.DEV_HEADER:
            raise ValueError("dev_header auth mode is forbidden in production")
        if self.max_request_bytes <= 0:
            raise ValueError("max_request_bytes must be positive")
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
