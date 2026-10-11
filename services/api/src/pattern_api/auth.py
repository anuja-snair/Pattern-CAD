"""OIDC bearer-token validation and PKCE helpers (P1-031; M4-110).

Clients use the Authorization Code flow with PKCE (S256) against the
organisation's identity provider; the API only validates the resulting access
tokens. Validation is strict and fails closed:

* only asymmetric algorithms (RS256, ES256) — never ``none`` or HMAC;
* key selected by ``kid`` from a configured JWKS (no per-request fetching);
* exact issuer and audience; ``exp``, ``iat`` and ``sub`` required;
* bounded clock skew, bounded token lifetime and token size.

A valid token identifies a *user*, not a tenant: tenant context still comes
from an explicit tenant selection checked against memberships (no default).
"""

from __future__ import annotations

import base64
import hashlib
import json
import secrets
import time
from dataclasses import dataclass
from typing import Any
from urllib.parse import urlencode

import jwt
from jwt import PyJWK

ALLOWED_ALGORITHMS = ("RS256", "ES256")
MAX_TOKEN_BYTES = 8192


class InvalidTokenError(Exception):
    """Token rejected; ``reason`` is safe to log, the token itself is not."""

    def __init__(self, reason: str) -> None:
        super().__init__(reason)
        self.reason = reason


@dataclass(frozen=True)
class Principal:
    issuer: str
    subject: str


class TokenVerifier:
    def __init__(
        self,
        issuer: str,
        audience: str,
        jwks_json: str,
        leeway_s: int = 30,
        max_age_s: int = 3600,
    ) -> None:
        self.issuer = issuer
        self.audience = audience
        self.leeway_s = leeway_s
        self.max_age_s = max_age_s
        doc = json.loads(jwks_json)
        self.keys: dict[str, PyJWK] = {}
        for k in doc.get("keys", []):
            if k.get("use", "sig") != "sig" or "kid" not in k:
                continue
            jwk = PyJWK(k)
            if jwk.algorithm_name not in ALLOWED_ALGORITHMS:
                continue
            self.keys[k["kid"]] = jwk
        if not self.keys:
            raise ValueError("JWKS contains no usable signing keys")

    def verify(self, token: str, now: float | None = None) -> Principal:
        if len(token) > MAX_TOKEN_BYTES:
            raise InvalidTokenError("token too large")
        try:
            header = jwt.get_unverified_header(token)
        except jwt.PyJWTError:
            raise InvalidTokenError("malformed token") from None
        alg, kid = header.get("alg"), header.get("kid")
        if alg not in ALLOWED_ALGORITHMS:
            raise InvalidTokenError("algorithm not allowed")
        key = self.keys.get(kid) if isinstance(kid, str) else None
        if key is None or key.algorithm_name != alg:
            raise InvalidTokenError("unknown signing key")
        current = time.time() if now is None else now
        try:
            claims: dict[str, Any] = jwt.decode(
                token,
                key=key.key,
                algorithms=[alg],
                audience=self.audience,
                issuer=self.issuer,
                leeway=self.leeway_s,
                options={"require": ["exp", "iat", "sub", "iss", "aud"]},
            )
        except jwt.ExpiredSignatureError:
            raise InvalidTokenError("token expired") from None
        except jwt.ImmatureSignatureError:
            raise InvalidTokenError("token not yet valid") from None
        except jwt.InvalidAudienceError:
            raise InvalidTokenError("wrong audience") from None
        except jwt.InvalidIssuerError:
            raise InvalidTokenError("wrong issuer") from None
        except jwt.MissingRequiredClaimError as exc:
            raise InvalidTokenError(f"missing claim {exc.claim}") from None
        except jwt.PyJWTError:
            raise InvalidTokenError("invalid token") from None
        iat, exp = claims["iat"], claims["exp"]
        if not isinstance(iat, (int, float)) or not isinstance(exp, (int, float)):
            raise InvalidTokenError("invalid time claims")
        if exp - iat > self.max_age_s:
            raise InvalidTokenError("token lifetime too long")
        if iat > current + self.leeway_s:
            raise InvalidTokenError("token issued in the future")
        sub = claims["sub"]
        if not isinstance(sub, str) or not (1 <= len(sub) <= 255):
            raise InvalidTokenError("invalid subject")
        return Principal(issuer=self.issuer, subject=sub)


# --------------------------------------------------------------------- PKCE
def _b64url(raw: bytes) -> str:
    return base64.urlsafe_b64encode(raw).rstrip(b"=").decode("ascii")


def new_code_verifier() -> str:
    """RFC 7636 verifier: 64 random bytes → 86 URL-safe characters."""
    return _b64url(secrets.token_bytes(64))


def code_challenge_s256(verifier: str) -> str:
    if not (43 <= len(verifier) <= 128):
        raise ValueError("code_verifier must be 43..128 characters")
    return _b64url(hashlib.sha256(verifier.encode("ascii")).digest())


def authorization_url(
    authorize_endpoint: str,
    client_id: str,
    redirect_uri: str,
    verifier: str,
    state: str,
    nonce: str,
    scope: str = "openid profile",
) -> str:
    """Authorization request for a public client (no client secret)."""
    query = urlencode(
        {
            "response_type": "code",
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "scope": scope,
            "state": state,
            "nonce": nonce,
            "code_challenge": code_challenge_s256(verifier),
            "code_challenge_method": "S256",
        }
    )
    return f"{authorize_endpoint}?{query}"
