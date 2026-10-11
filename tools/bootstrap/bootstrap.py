#!/usr/bin/env python3
"""Bootstrap / environment preflight (FND-020; Phase 1 'Mandatory initial sequence').

Checks CPU architecture, pinned toolchains (Rust, Node, pnpm, Python, uv),
native desktop prerequisites, container runtime, ports and fixture
availability. With --install it installs *project-local* dependencies only
(frozen lockfiles). It never installs global/privileged software.

  python3 tools/bootstrap/bootstrap.py            # report, warnings only
  python3 tools/bootstrap/bootstrap.py --strict   # pin mismatches fail (CI)
  python3 tools/bootstrap/bootstrap.py --install  # + frozen project installs
"""

from __future__ import annotations

import argparse
import json
import pathlib
import platform
import re
import shutil
import socket
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
OK, WARN, FAIL = "ok", "warn", "FAIL"


def run(cmd: list[str]) -> str | None:
    exe = shutil.which(cmd[0])
    if exe is None:
        return None
    try:
        return subprocess.run(
            [exe, *cmd[1:]], cwd=ROOT, capture_output=True, text=True, timeout=60, check=False
        ).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        return None


def version_of(text: str | None) -> str | None:
    if not text:
        return None
    m = re.search(r"(\d+\.\d+\.\d+)", text)
    return m.group(1) if m else None


def pins() -> dict[str, str]:
    return {
        "rust": tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"],
        "node": (ROOT / ".nvmrc").read_text().strip(),
        "pnpm": json.loads((ROOT / "package.json").read_text())["packageManager"].split("@")[1],
        "python": (ROOT / ".python-version").read_text().strip(),
    }


def port_free(port: int) -> bool:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        return s.connect_ex(("127.0.0.1", port)) != 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--strict", action="store_true", help="pin mismatches are failures")
    ap.add_argument("--install", action="store_true", help="install project-local dependencies")
    args = ap.parse_args()
    p = pins()
    rows: list[tuple[str, str, str]] = []
    mismatch = FAIL if args.strict else WARN

    arch = platform.machine().lower()
    rows.append(
        ("cpu architecture", OK if arch in {"x86_64", "amd64", "arm64", "aarch64"} else FAIL, arch)
    )

    checks = [
        ("rustc", ["rustc", "--version"], p["rust"], True),
        ("node", ["node", "--version"], p["node"], True),
        ("pnpm", ["pnpm", "--version"], p["pnpm"], True),
        ("python", [sys.executable, "--version"], p["python"], True),
        ("uv", ["uv", "--version"], None, True),
        ("git", ["git", "--version"], None, True),
        ("docker", ["docker", "--version"], None, False),
    ]
    for name, cmd, pin, required in checks:
        out = run(cmd) if cmd[0] != sys.executable else platform.python_version()
        found = version_of(out)
        if found is None:
            rows.append((name, FAIL if required else WARN, "not found"))
        elif pin is not None and found != pin:
            rows.append((name, mismatch, f"{found} (pinned {pin})"))
        else:
            rows.append((name, OK, found))

    if sys.platform.startswith("linux"):
        webkit = run(["pkg-config", "--modversion", "webkit2gtk-4.1"])
        rows.append(
            (
                "webkit2gtk-4.1 (desktop)",
                OK if webkit else WARN,
                webkit or "missing: desktop build unavailable",
            )
        )

    for port, use in ((5173, "web dev"), (8000, "api dev"), (5432, "postgres")):
        rows.append(
            (
                f"port {port} ({use})",
                OK if port_free(port) else WARN,
                "free" if port_free(port) else "in use",
            )
        )

    for rel in ("fixtures/contracts", "contracts/json-schema", "migrations"):
        rows.append(
            (
                rel,
                OK if (ROOT / rel).is_dir() else FAIL,
                "present" if (ROOT / rel).is_dir() else "missing",
            )
        )

    width = max(len(r[0]) for r in rows)
    for name, status, detail in rows:
        print(f"  [{status:>4}] {name:<{width}}  {detail}")
    failed = any(s == FAIL for _, s, _ in rows)

    if args.install and not failed:
        for cmd in (
            ["pnpm", "install", "--frozen-lockfile"],
            ["uv", "sync", "--frozen", "--all-packages"],
            ["cargo", "fetch", "--locked"],
        ):
            print("$ " + " ".join(cmd))
            if subprocess.run(cmd, cwd=ROOT, check=False).returncode != 0:
                print("bootstrap: install step failed")
                return 1
    print("bootstrap: " + ("FAILED" if failed else "OK"))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
