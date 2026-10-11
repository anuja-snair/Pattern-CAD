"""Authoritative package verification through the kernel CLI (P1-034; M4-070).

The control plane never parses geometry. It hands the uploaded bytes to the
``pattern-kernel verify`` tool (crates/cli, the same reader the desktop uses)
and records the structured outcome. No tool configured → uploads fail closed.
"""

from __future__ import annotations

import json
import os
import subprocess
import tempfile
from dataclasses import dataclass
from typing import Any

OUTCOME_SCHEMA = "pattern-kernel-verify/0.1"


class KernelUnavailableError(Exception):
    pass


@dataclass(frozen=True)
class VerifyResult:
    ok: bool
    engine_version: str
    error: str | None
    package: dict[str, Any] | None


class KernelVerifier:
    def __init__(self, cli_path: str, timeout_s: float = 30.0) -> None:
        self.cli_path = cli_path
        self.timeout_s = timeout_s

    def verify(self, data: bytes) -> VerifyResult:
        if not self.cli_path or not os.path.isfile(self.cli_path):
            raise KernelUnavailableError("kernel verifier is not configured")
        with tempfile.TemporaryDirectory(prefix="pattx-verify-") as d:
            path = os.path.join(d, "upload.pattx")
            with open(path, "wb") as fh:
                fh.write(data)
            try:
                proc = subprocess.run(  # noqa: S603 - fixed binary, no shell, path we created
                    [self.cli_path, "verify", path],
                    capture_output=True,
                    timeout=self.timeout_s,
                    check=False,
                    env={"PATH": "/usr/bin:/bin"},
                )
            except (OSError, subprocess.TimeoutExpired) as e:
                raise KernelUnavailableError(type(e).__name__) from None
        if proc.returncode not in (0, 2):
            raise KernelUnavailableError(f"kernel exited with {proc.returncode}")
        try:
            out = json.loads(proc.stdout)
        except json.JSONDecodeError:
            raise KernelUnavailableError("kernel produced no outcome") from None
        if out.get("schema_version") != OUTCOME_SCHEMA or out.get("ok") is not (proc.returncode == 0):
            raise KernelUnavailableError("unexpected kernel outcome")
        return VerifyResult(
            ok=bool(out["ok"]),
            engine_version=str(out["engine_version"]),
            error=out.get("error"),
            package=out.get("package"),
        )
