from __future__ import annotations

import pytest
from fastapi.testclient import TestClient
from pattern_api.app import create_app
from pattern_api.settings import AuthMode, Settings

TENANT = "0b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01"
ACTOR = "6a1b0f6c-2d55-4a7e-8d61-0f3c9d8e7b02"


@pytest.fixture
def client() -> TestClient:
    return TestClient(
        create_app(Settings(auth_mode=AuthMode.DEV_HEADER)), raise_server_exceptions=False
    )


@pytest.fixture
def closed_client() -> TestClient:
    return TestClient(create_app(Settings()), raise_server_exceptions=False)
