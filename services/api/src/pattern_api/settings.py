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


@dataclass(frozen=True)
class Settings:
    environment: str = "development"
    auth_mode: AuthMode = AuthMode.NONE
    max_request_bytes: int = 1_048_576

    @staticmethod
    def from_env() -> Settings:
        s = Settings(
            environment=os.environ.get("PATTERN_API_ENV", "development"),
            auth_mode=AuthMode(os.environ.get("PATTERN_API_AUTH_MODE", AuthMode.NONE.value)),
            max_request_bytes=int(os.environ.get("PATTERN_API_MAX_REQUEST_BYTES", "1048576")),
        )
        s.check()
        return s

    def check(self) -> None:
        if self.environment == "production" and self.auth_mode is AuthMode.DEV_HEADER:
            raise ValueError("dev_header auth mode is forbidden in production")
        if self.max_request_bytes <= 0:
            raise ValueError("max_request_bytes must be positive")
