"""Content-addressed artifact storage (P1-034; M4-060).

Objects are immutable and addressed by SHA-256 *within a tenant prefix*:
``tenants/<tenant-uuid>/sha256/<aa>/<sha256>``. Deduplication never crosses
tenants, so one tenant can never learn whether another holds the same bytes.

The filesystem implementation writes a temp file, fsyncs it and atomically
renames it into place; reads re-hash the bytes and refuse corrupt objects.
Server-side encryption, lifecycle tiers and legal hold belong to the managed
object store deployments (P1-054/P1-055) behind the same interface.
"""

from __future__ import annotations

import hashlib
import os
import pathlib
import re
import tempfile
import uuid
from typing import Protocol

SHA256_RE = re.compile(r"^[0-9a-f]{64}$")


class CorruptObjectError(Exception):
    """Stored bytes no longer match their content address."""


def object_key(tenant_id: uuid.UUID, sha256: str) -> str:
    if not SHA256_RE.match(sha256):
        raise ValueError("sha256 must be 64 lowercase hex characters")
    return f"tenants/{tenant_id}/sha256/{sha256[:2]}/{sha256}"


class ObjectStore(Protocol):
    def put(self, tenant_id: uuid.UUID, data: bytes) -> tuple[str, str]:
        """Store ``data``; returns ``(sha256, object_key)``. Idempotent."""
        ...

    def get(self, tenant_id: uuid.UUID, sha256: str) -> bytes:
        """Return verified bytes; ``FileNotFoundError`` / ``CorruptObjectError``."""
        ...


class FilesystemObjectStore:
    def __init__(self, root: str | os.PathLike[str]) -> None:
        self.root = pathlib.Path(root).resolve()
        self.root.mkdir(parents=True, exist_ok=True)

    def _path(self, tenant_id: uuid.UUID, sha256: str) -> pathlib.Path:
        p = (self.root / object_key(tenant_id, sha256)).resolve()
        if self.root not in p.parents:  # defence in depth; keys are uuid+hex only
            raise ValueError("object path escapes the store root")
        return p

    def put(self, tenant_id: uuid.UUID, data: bytes) -> tuple[str, str]:
        sha = hashlib.sha256(data).hexdigest()
        path = self._path(tenant_id, sha)
        if path.exists():
            try:
                self.get(tenant_id, sha)
                return sha, object_key(tenant_id, sha)
            except CorruptObjectError:
                pass  # repair by rewriting the correct bytes below
        path.parent.mkdir(parents=True, exist_ok=True)
        fd, tmp = tempfile.mkstemp(dir=path.parent, prefix=".tmp-")
        try:
            with os.fdopen(fd, "wb") as fh:
                fh.write(data)
                fh.flush()
                os.fsync(fh.fileno())
            os.replace(tmp, path)
        except BaseException:
            pathlib.Path(tmp).unlink(missing_ok=True)
            raise
        return sha, object_key(tenant_id, sha)

    def get(self, tenant_id: uuid.UUID, sha256: str) -> bytes:
        data = self._path(tenant_id, sha256).read_bytes()
        if hashlib.sha256(data).hexdigest() != sha256:
            raise CorruptObjectError(sha256)
        return data
