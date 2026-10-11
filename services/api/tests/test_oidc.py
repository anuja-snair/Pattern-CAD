"""P1-031: OIDC bearer validation, membership-scoped tenant context, PKCE."""

from __future__ import annotations

import base64
import hashlib
import json
import time
import uuid
from urllib.parse import parse_qs, urlparse

import jwt
import pytest
from cryptography.hazmat.primitives.asymmetric import ec, rsa
from fastapi.testclient import TestClient
from jwt.algorithms import ECAlgorithm, RSAAlgorithm
from pattern_api.app import create_app
from pattern_api.auth import (
    InvalidTokenError,
    TokenVerifier,
    authorization_url,
    code_challenge_s256,
    new_code_verifier,
)
from pattern_api.membership import InMemoryDirectory, Membership
from pattern_api.settings import AuthMode, Settings

ISS = "https://idp.example.test"
AUD = "pattern-cad-api"
TENANT_A = uuid.UUID("0b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01")
TENANT_B = uuid.UUID("7c2e1f00-1d7e-4c51-9a0d-5d1f0d1a3a02")
USER = uuid.UUID("6a1b0f6c-2d55-4a7e-8d61-0f3c9d8e7b02")

RSA_KEY = rsa.generate_private_key(public_exponent=65537, key_size=2048)
EC_KEY = ec.generate_private_key(ec.SECP256R1())
OTHER_KEY = rsa.generate_private_key(public_exponent=65537, key_size=2048)


def jwks() -> str:
    r = json.loads(RSAAlgorithm.to_jwk(RSA_KEY.public_key()))
    r.update(kid="rsa1", use="sig", alg="RS256")
    e = json.loads(ECAlgorithm.to_jwk(EC_KEY.public_key()))
    e.update(kid="ec1", use="sig", alg="ES256")
    return json.dumps({"keys": [r, e]})


def token(**over) -> str:
    now = int(time.time())
    claims = {"iss": ISS, "aud": AUD, "sub": "user-123", "iat": now, "exp": now + 600}
    claims.update(over.pop("claims", {}))
    for k in over.pop("drop", []):
        claims.pop(k)
    key = over.pop("key", RSA_KEY)
    alg = over.pop("alg", "RS256")
    kid = over.pop("kid", "rsa1")
    return jwt.encode(claims, key, algorithm=alg, headers={"kid": kid})


def verifier() -> TokenVerifier:
    return TokenVerifier(ISS, AUD, jwks())


def test_valid_rs256_and_es256_tokens():
    assert verifier().verify(token()).subject == "user-123"
    assert verifier().verify(token(key=EC_KEY, alg="ES256", kid="ec1")).subject == "user-123"


@pytest.mark.parametrize(
    ("make", "reason"),
    [
        (lambda: token(claims={"iss": "https://evil.test"}), "wrong issuer"),
        (lambda: token(claims={"aud": "other-api"}), "wrong audience"),
        (
            lambda: token(claims={"exp": int(time.time()) - 3600, "iat": int(time.time()) - 4000}),
            "token expired",
        ),
        (lambda: token(claims={"nbf": int(time.time()) + 3600}), "token not yet valid"),
        (lambda: token(drop=["sub"]), "missing claim sub"),
        (lambda: token(drop=["exp"]), "missing claim exp"),
        (lambda: token(kid="unknown"), "unknown signing key"),
        (lambda: token(key=OTHER_KEY), "invalid token"),
        (lambda: token(key=EC_KEY, alg="ES256", kid="rsa1"), "unknown signing key"),
        (
            lambda: jwt.encode(
                {"iss": ISS, "aud": AUD, "sub": "x", "iat": 1, "exp": 2**40},
                "secret",
                algorithm="HS256",
                headers={"kid": "rsa1"},
            ),
            "algorithm not allowed",
        ),
        (
            lambda: token(claims={"iat": int(time.time()), "exp": int(time.time()) + 90_000}),
            "token lifetime too long",
        ),
        (
            lambda: token(claims={"iat": int(time.time()) + 600, "exp": int(time.time()) + 900}),
            "token not yet valid",
        ),
        (lambda: "not.a.jwt", "malformed token"),
        (lambda: "x" * 9000, "token too large"),
    ],
)
def test_invalid_tokens_are_rejected(make, reason):
    with pytest.raises(InvalidTokenError) as exc:
        verifier().verify(make())
    assert exc.value.reason == reason


def test_alg_none_is_rejected():
    header = base64.urlsafe_b64encode(b'{"alg":"none","kid":"rsa1"}').rstrip(b"=").decode()
    body = (
        base64.urlsafe_b64encode(json.dumps({"iss": ISS, "aud": AUD, "sub": "x"}).encode())
        .rstrip(b"=")
        .decode()
    )
    with pytest.raises(InvalidTokenError) as exc:
        verifier().verify(f"{header}.{body}.")
    assert exc.value.reason == "algorithm not allowed"


def test_jwks_without_signing_keys_is_refused():
    with pytest.raises(ValueError):
        TokenVerifier(ISS, AUD, json.dumps({"keys": [{"kty": "oct", "k": "abc", "kid": "h"}]}))


def client() -> TestClient:
    d = InMemoryDirectory()
    d.add(ISS, "user-123", TENANT_A, Membership(user_id=USER, roles=frozenset({"pattern_maker"})))
    s = Settings(auth_mode=AuthMode.OIDC, oidc_issuer=ISS, oidc_audience=AUD, oidc_jwks_json=jwks())
    return TestClient(create_app(s, membership_directory=d), raise_server_exceptions=False)


def test_api_resolves_membership_scoped_context():
    r = client().get(
        "/v1/context", headers={"Authorization": f"Bearer {token()}", "X-Tenant-Id": str(TENANT_A)}
    )
    assert r.status_code == 200, r.text
    assert r.json() == {
        "tenant_id": str(TENANT_A),
        "actor_id": str(USER),
        "roles": ["pattern_maker"],
    }


def test_api_failures_fail_closed_without_leaks():
    c = client()
    r = c.get("/v1/context", headers={"X-Tenant-Id": str(TENANT_A)})
    assert r.status_code == 401 and r.headers["WWW-Authenticate"].startswith("Bearer")
    r = c.get(
        "/v1/context",
        headers={
            "Authorization": f"Bearer {token(claims={'aud': 'x'})}",
            "X-Tenant-Id": str(TENANT_A),
        },
    )
    assert r.status_code == 401 and r.json()["code"] == "unauthenticated"
    assert "audience" not in r.text, "rejection reason is not disclosed to the caller"
    # Non-member and nonexistent tenants are indistinguishable.
    r1 = c.get(
        "/v1/context", headers={"Authorization": f"Bearer {token()}", "X-Tenant-Id": str(TENANT_B)}
    )
    r2 = c.get(
        "/v1/context",
        headers={"Authorization": f"Bearer {token()}", "X-Tenant-Id": str(uuid.uuid4())},
    )
    assert r1.status_code == r2.status_code == 403
    assert r1.json()["code"] == r2.json()["code"] == "tenant_access_denied"
    # Token valid but no tenant selected: still no default tenant.
    r = c.get("/v1/context", headers={"Authorization": f"Bearer {token()}"})
    assert r.json()["code"] == "tenant_context_required"


def test_oidc_settings_are_validated():
    with pytest.raises(ValueError):
        create_app(Settings(auth_mode=AuthMode.OIDC))
    with pytest.raises(ValueError):
        create_app(
            Settings(
                environment="production",
                auth_mode=AuthMode.OIDC,
                oidc_issuer="http://idp",
                oidc_audience=AUD,
                oidc_jwks_json=jwks(),
            )
        )


def test_pkce_s256_matches_rfc7636_example():
    # RFC 7636 Appendix B.
    v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
    assert code_challenge_s256(v) == "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    fresh = new_code_verifier()
    assert 43 <= len(fresh) <= 128 and fresh != new_code_verifier()
    with pytest.raises(ValueError):
        code_challenge_s256("short")


def test_authorization_url_is_public_client_pkce():
    v = new_code_verifier()
    url = authorization_url(
        "https://idp.example.test/authorize", "desktop", "http://127.0.0.1:53682/cb", v, "st", "nn"
    )
    q = parse_qs(urlparse(url).query)
    assert q["code_challenge_method"] == ["S256"]
    assert q["code_challenge"] == [
        base64.urlsafe_b64encode(hashlib.sha256(v.encode()).digest()).rstrip(b"=").decode()
    ]
    assert "client_secret" not in q and q["response_type"] == ["code"]
