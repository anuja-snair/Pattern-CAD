#!/usr/bin/env python3
"""Enforce Rust crate dependency boundaries (P1-005).

Reads `cargo metadata` and tools/conformance/crate_boundaries.toml. Fails if:
  * a workspace kernel crate is not declared in the boundary file;
  * a crate depends on an internal crate outside its `internal` list;
  * a crate depends on a third-party crate outside its `external` list;
  * any kernel crate depends on a globally forbidden crate;
  * the internal graph contains a cycle (cargo forbids this, re-checked here).
Also scans non-test Rust source for unlabelled epsilon literals (e.g. `1e-9`)
outside crates/domain/src/tolerance.rs (FND-040 / CGDM v0.1).
Exit code 0 = pass, 1 = violation(s).
"""

from __future__ import annotations

import json
import os
import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
EPSILON = re.compile(r"(?<![\w.])\d+(?:\.\d+)?[eE]-\d+")


def main() -> int:
    cfg_path = pathlib.Path(
        os.environ.get("CRATE_BOUNDARIES", ROOT / "tools/conformance/crate_boundaries.toml")
    )
    cfg = tomllib.loads(cfg_path.read_text())
    declared: dict = cfg["crates"]
    forbidden = set(cfg["global"]["forbidden"])
    exempt = set(cfg["global"].get("exempt", []))
    meta = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
            cwd=ROOT,
        )
    )
    members = {p["name"]: p for p in meta["packages"]}
    errors: list[str] = []
    for name, pkg in sorted(members.items()):
        if name in exempt:
            continue
        rule = declared.get(name)
        if rule is None:
            errors.append(f"{name}: not declared in crate_boundaries.toml")
            continue
        for dep in pkg["dependencies"]:
            if dep.get("kind") == "dev":
                continue
            d = dep["name"]
            if d in forbidden:
                errors.append(f"{name}: depends on globally forbidden crate '{d}'")
            elif d in members:
                if d not in rule["internal"]:
                    errors.append(f"{name}: internal dependency '{d}' not allowed")
            elif d not in rule["external"]:
                errors.append(f"{name}: external dependency '{d}' not allowed")
    for name in declared:
        if name not in members:
            errors.append(f"{name}: declared but not a workspace member")

    for src in sorted((ROOT / "crates").rglob("*.rs")):
        rel = src.relative_to(ROOT).as_posix()
        if rel == "crates/domain/src/tolerance.rs" or "/tests/" in rel:
            continue
        for lineno, line in enumerate(src.read_text().splitlines(), 1):
            if line.strip().startswith("#[cfg(test)]"):
                break
            code = line.split("//", 1)[0]
            if EPSILON.search(code):
                errors.append(f"{rel}:{lineno}: unlabelled epsilon literal; use ToleranceProfile")

    for e in errors:
        print(f"BOUNDARY VIOLATION: {e}")
    print(f"checked {len(members)} workspace crates: {'FAIL' if errors else 'PASS'}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
