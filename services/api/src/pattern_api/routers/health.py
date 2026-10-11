from __future__ import annotations

from typing import Literal

from fastapi import APIRouter
from pydantic import BaseModel

from .. import API_VERSION, __version__

router = APIRouter(tags=["health"])


class Health(BaseModel):
    status: Literal["ok"]
    service: Literal["pattern-api"]
    version: str
    api_version: str


def _health() -> Health:
    return Health(status="ok", service="pattern-api", version=__version__, api_version=API_VERSION)


@router.get("/health", response_model=Health, operation_id="health_liveness")
def liveness() -> Health:
    """Liveness probe for container orchestration."""
    return _health()


@router.get("/v1/health", response_model=Health, operation_id="health_v1")
def health_v1() -> Health:
    return _health()
