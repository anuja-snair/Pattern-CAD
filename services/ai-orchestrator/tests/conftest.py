from __future__ import annotations

import pathlib
import uuid

import pytest
from pattern_ai.gateway import Gateway, TenantAiPolicy
from pattern_ai.mock_handlers import HANDLERS
from pattern_ai.providers import MockProvider
from pattern_ai.registry import MeasurementRegistry, StyleRegistry

ROOT = pathlib.Path(__file__).resolve().parents[3]
FIX = ROOT / "fixtures" / "mock_trouser"
POLICY = TenantAiPolicy(ai_enabled=True, allowed_providers=frozenset({"mock"}))


@pytest.fixture
def tenant() -> uuid.UUID:
    return uuid.uuid4()


@pytest.fixture
def gateway() -> Gateway:
    return Gateway([MockProvider(handlers=dict(HANDLERS))])


@pytest.fixture(scope="session")
def mreg() -> MeasurementRegistry:
    return MeasurementRegistry.load(FIX / "measurement_registry.json")


@pytest.fixture(scope="session")
def sreg() -> StyleRegistry:
    return StyleRegistry.load(FIX / "style_registry.json")
