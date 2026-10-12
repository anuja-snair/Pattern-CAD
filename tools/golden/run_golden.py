"""Complete Phase 1 golden and adversarial suite (P1-059) — `make golden`.

Runs every golden and adversarial check that Phase 1 relies on, records exact
commands, durations and outcomes in one report, and fails if any required suite
fails or is skipped. Nothing is "assumed passed": a suite whose prerequisite is
missing (e.g. no PostgreSQL) is reported as `skipped` and fails the gate unless
`--allow-skip` is given (which marks the report `partial`).

Usage:
  python tools/golden/run_golden.py [--report golden-report.json] [--only a,b] [--allow-skip]
  python tools/golden/run_golden.py --update-manifest   # after a reviewed golden change
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable
from dataclasses import dataclass
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "fixtures" / "GOLDEN_MANIFEST.json"
KERNEL = ROOT / "target" / "debug" / ("pattern-kernel.exe" if os.name == "nt" else "pattern-kernel")
ENGINE_PLACEHOLDER = "<engine>"


@dataclass
class Suite:
    suite_id: str
    kind: str  # golden | adversarial
    covers: str
    run: Callable[[], tuple[str, str, list[str]]]  # -> (status, detail, commands)


def _sh(cmd: list[str], env: dict[str, str] | None = None, cwd: pathlib.Path = ROOT) -> tuple[bool, str]:
    p = subprocess.run(cmd, cwd=cwd, env={**os.environ, **(env or {})}, capture_output=True, text=True, check=False)
    text = p.stdout + p.stderr
    tail = text.strip().splitlines()[-12:]
    counts = [int(m) for m in re.findall(r"test result: \w+\. (\d+) passed", text)]
    if counts:  # cargo prints one line per test binary; summarise them
        tail.append(f"cargo: {sum(counts)} tests passed across {len(counts)} test binaries")
    return p.returncode == 0, "\n".join(tail)


def _cmd(
    cmd: list[str], env: dict[str, str] | None = None, needs: list[str] | None = None, cwd: pathlib.Path = ROOT
) -> Callable[[], tuple[str, str, list[str]]]:
    def run() -> tuple[str, str, list[str]]:
        shown = " ".join(f"{k}={v}" for k, v in (env or {}).items()) + (" " if env else "") + " ".join(cmd)
        missing = [n for n in needs or [] if not os.environ.get(n) and shutil.which(n) is None]
        if missing:
            return "skipped", f"missing prerequisite: {', '.join(missing)}", [shown]
        ok, tail = _sh(cmd, env, cwd)
        return ("passed" if ok else "failed"), tail, [shown]

    return run


def _cargo(*args: str) -> list[str]:
    extra = os.environ.get("GOLDEN_CARGO_ARGS", "").split()
    return ["cargo", *args[:1], *extra, *args[1:]] if extra else ["cargo", *args]


# ------------------------------------------------------------------ fixture manifest


def fixture_digests() -> dict[str, str]:
    out = {}
    for p in sorted((ROOT / "fixtures").rglob("*")):
        if p.is_file() and p != MANIFEST and "__pycache__" not in p.parts:
            out[p.relative_to(ROOT).as_posix()] = hashlib.sha256(p.read_bytes()).hexdigest()
    return out


def manifest_suite() -> tuple[str, str, list[str]]:
    if not MANIFEST.exists():
        return "failed", "fixtures/GOLDEN_MANIFEST.json missing (run --update-manifest after review)", []
    want = json.loads(MANIFEST.read_text())["files"]
    have = fixture_digests()
    changed = sorted(k for k in want if k in have and want[k] != have[k])
    added = sorted(set(have) - set(want))
    removed = sorted(set(want) - set(have))
    if changed or added or removed:
        return "failed", json.dumps({"changed": changed, "added": added, "removed": removed}), []
    return "passed", f"{len(have)} golden/fixture files match the reviewed manifest", []


# ------------------------------------------------------------------ CLI goldens


def _kernel(*args: str) -> tuple[int, Any]:
    p = subprocess.run([str(KERNEL), *args], capture_output=True, check=False)
    try:
        return p.returncode, json.loads(p.stdout)
    except json.JSONDecodeError:
        return p.returncode, None


def _norm(x: Any) -> Any:
    if isinstance(x, dict):
        return {k: (ENGINE_PLACEHOLDER if k == "engine_version" else _norm(v)) for k, v in x.items()}
    if isinstance(x, list):
        return [_norm(v) for v in x]
    return x


def cli_suite() -> tuple[str, str, list[str]]:
    cmds = ["cargo build -p pattern_cli"]
    ok, tail = _sh(_cargo("build", "--locked", "-q", "-p", "pattern_cli"))
    if not ok:
        return "failed", tail, cmds
    fx = ROOT / "fixtures"
    base, output = (
        fx / "mock_trouser" / "mock_trouser_phase1.pattx",
        fx / "mock_trouser" / "generation" / "output.pattx",
    )
    problems: list[str] = []
    for pkg in (base, output):
        cmds.append(f"pattern-kernel verify {pkg.relative_to(ROOT).as_posix()}")
        code, out = _kernel("verify", str(pkg))
        if code != 0 or not (out or {}).get("ok"):
            problems.append(f"verify {pkg.name}: exit {code}")
    code, out = _kernel("verify", str(base))
    want = json.loads((fx / "mock_trouser" / "production_report.json").read_text())
    if code != 0 or _norm(out["package"]["production"]) != want:
        problems.append("production report differs from fixtures/mock_trouser/production_report.json")
    with tempfile.TemporaryDirectory() as tmp:
        dxf = pathlib.Path(tmp) / "out.dxf"
        cmds.append("pattern-kernel dxf-export mock_trouser_phase1.pattx --out out.dxf")
        code, out = _kernel("dxf-export", str(base), "--out", str(dxf))
        if code != 0 or dxf.read_bytes() != (fx / "interchange" / "mock_trouser_pcad_neutral.dxf").read_bytes():
            problems.append("DXF export is not byte-identical to fixtures/interchange/mock_trouser_pcad_neutral.dxf")
        if _norm(out) != json.loads((fx / "interchange" / "mock_trouser_round_trip.json").read_text()):
            problems.append("round-trip report differs from fixtures/interchange/mock_trouser_round_trip.json")
        # Determinism: the same synthetic package twice is byte-identical.
        ids = ["--tenant", "6184b2d1-f5de-5035-8bcc-e8e03a156aba", "--project", "ac33decc-c612-55b2-8c0c-e3aee6578aef",
               "--revision", "dfb5b5c0-0537-50d0-8470-679de0f944d1",
               "--created-at", "2026-10-11T00:00:00Z"]  # fmt: skip
        a, b = pathlib.Path(tmp) / "a.pattx", pathlib.Path(tmp) / "b.pattx"
        cmds.append("pattern-kernel synthetic-package … (twice, same inputs)")
        _kernel("synthetic-package", *ids, "--out", str(a))
        _kernel("synthetic-package", *ids, "--out", str(b))
        if not a.exists() or a.read_bytes() != b.read_bytes():
            problems.append("synthetic-package is not deterministic")
        # SPIKE-001 internal-prototype draft: CLI output is byte-identical to the goldens.
        dr = fx / "drafts" / "zarapkar_pleated_pants"
        pkg, rep, drawing = (pathlib.Path(tmp) / n for n in ("d.pattx", "d.json", "d.svg"))
        cmds.append("pattern-kernel draft pleated_pants.draft inputs_book_example.json --out … --report … --svg …")
        code, _ = _kernel("draft", str(dr / "pleated_pants.draft"), str(dr / "inputs_book_example.json"),
                          "--out", str(pkg), "--report", str(rep), "--svg", str(drawing))  # fmt: skip
        expected = dr / "expected"
        if code != 0 or not pkg.exists():
            problems.append(f"draft command failed (exit {code})")
        else:
            for got, want in ((pkg, "pleated_pants.pattx"), (rep, "report.json"), (drawing, "preview.svg")):
                if got.read_bytes() != (expected / want).read_bytes():
                    problems.append(f"draft output differs from fixtures/drafts/zarapkar_pleated_pants/expected/{want}")
    return (
        ("failed" if problems else "passed"),
        "; ".join(problems)
        or "verify, production report, DXF bytes, round trip, package determinism and draft prototype match goldens",
        cmds,
    )


def adversarial_suite() -> tuple[str, str, list[str]]:
    sys.path.insert(0, str(pathlib.Path(__file__).parent))
    import adversarial

    ok, tail = _sh(_cargo("build", "--locked", "-q", "-p", "pattern_cli"))
    if not ok:
        return "failed", tail, ["cargo build -p pattern_cli"]
    report = adversarial.run(str(KERNEL))
    (ROOT / "adversarial-report.json").write_text(json.dumps(report, indent=2) + "\n")
    bad = [f"{c['case_id']}: {c['note']}" for c in report["cases"] if c["status"] != "passed"]
    detail = f"{report['total'] - report['failed']}/{report['total']} hostile inputs refused safely" + (
        f"; failures: {bad}" if bad else ""
    )
    return (
        ("passed" if report["passed"] else "failed"),
        detail,
        ["python tools/golden/adversarial.py --kernel target/debug/pattern-kernel"],
    )


def suites() -> list[Suite]:
    db = {"PATTERN_REQUIRE_DB": "1", "PATTERN_REQUIRE_KERNEL": "1", "PATTERN_KERNEL_CLI": str(KERNEL)}
    # GOLDEN_PYTHON selects an existing environment instead of `uv run` (offline hosts).
    forced = os.environ.get("GOLDEN_PYTHON")
    uv = ["uv", "run"] if shutil.which("uv") and not forced else []
    interp = forced or sys.executable
    py = [*uv, "python"] if uv else [interp]
    pytest = [*uv, "pytest", "-q"] if uv else [interp, "-m", "pytest", "-q"]
    return [
        Suite(
            "fixtures.manifest",
            "golden",
            "Every committed golden/fixture file matches the reviewed digest manifest",
            manifest_suite,
        ),
        Suite(
            "kernel.goldens",
            "golden",
            "Rust kernel tests incl. byte-exact .pattx, generation, production report, view and DXF goldens",
            _cmd(_cargo("test", "--locked", "--no-fail-fast", "-q")),
        ),
        Suite(
            "kernel.replay_10k",
            "golden",
            "Fixed-seed 10,000-command replay vs cross-platform golden (M1-110)",
            _cmd(
                _cargo(
                    "test",
                    "--release",
                    "--locked",
                    "-q",
                    "-p",
                    "pattern_commands",
                    "--test",
                    "history_journal",
                    "fixed_seed",
                ),
                {"PATTERN_REPLAY_N": "10000"},
            ),
        ),
        Suite("kernel.cli", "golden", "Kernel CLI reproduces committed packages, reports and DXF bytes", cli_suite),
        Suite(
            "contracts",
            "golden",
            "JSON Schemas, fixtures and OpenAPI drift",
            _cmd([*py, "tools/conformance/validate_contracts.py"]),
        ),
        Suite(
            "boundaries",
            "golden",
            "Crate dependency boundaries and epsilon conformance",
            _cmd([*py, "tools/conformance/check_crate_boundaries.py"]),
        ),
        Suite(
            "web",
            "golden",
            "Web unit tests incl. camera/viewport goldens and workflow screens",
            _cmd(["pnpm", "-r", "run", "test"], needs=["pnpm"]),
        ),
        Suite(
            "ai.eval",
            "golden",
            "AI extraction/plan evaluation against thresholds; firewall and redaction tests",
            _cmd(
                [*pytest, "services/ai-orchestrator/tests"],
                {"PATTERN_AI_EVAL_REPORT": str(ROOT / "ai-eval-report.json")},
            ),
        ),
        Suite(
            "db.rls",
            "adversarial",
            "Migrations on PostgreSQL 18 + pgvector and two-tenant RLS isolation",
            _cmd([*pytest, "tests/db"], db, needs=["PATTERN_TEST_DATABASE_URL"]),
        ),
        Suite(
            "api.integration",
            "adversarial",
            "API: OIDC/authz negatives, tenant isolation, approvals, release gate, audit, sync conflicts",
            _cmd([*pytest, "services/api/tests"], db, needs=["PATTERN_TEST_DATABASE_URL"]),
        ),
        Suite(
            "kernel.adversarial",
            "adversarial",
            "Hostile .pattx/DXF/plan inputs refused within time and memory limits",
            adversarial_suite,
        ),
    ]


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--report", default=str(ROOT / "golden-report.json"))
    ap.add_argument("--only", help="comma-separated suite IDs")
    ap.add_argument("--allow-skip", action="store_true")
    ap.add_argument("--update-manifest", action="store_true")
    a = ap.parse_args(argv)
    if a.update_manifest:
        MANIFEST.write_text(
            json.dumps({"schema_version": "golden-manifest/0.1", "files": fixture_digests()}, indent=2) + "\n"
        )
        print(f"wrote {MANIFEST.relative_to(ROOT)} — commit it only after reviewing the golden diff")
        return 0
    chosen = set(a.only.split(",")) if a.only else None
    results = []
    for s in suites():
        if chosen is not None and s.suite_id not in chosen:
            continue
        t0 = time.monotonic()
        print(f"… {s.suite_id}", flush=True)
        try:
            status, detail, cmds = s.run()
        except Exception as e:  # noqa: BLE001 - a crashing suite is a failed suite
            status, detail, cmds = "failed", f"{type(e).__name__}: {e}", []
        secs = round(time.monotonic() - t0, 1)
        mark = "ok" if status == "passed" else status.upper()
        last = detail.splitlines()[-1] if detail else ""
        print(f"{mark:<8}{s.suite_id:<20}{secs:>7}s  {last}"[:220], flush=True)
        results.append(
            {
                "suite_id": s.suite_id,
                "kind": s.kind,
                "covers": s.covers,
                "status": status,
                "seconds": secs,
                "commands": cmds,
                "detail": detail[-4000:],
            }
        )
    failed = [r["suite_id"] for r in results if r["status"] == "failed"]
    skipped = [r["suite_id"] for r in results if r["status"] == "skipped"]
    passed = not failed and (not skipped or a.allow_skip)
    commit = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True, check=False
    ).stdout.strip()
    report = {
        "schema_version": "phase1-golden-report/0.1",
        "commit": commit,
        "generated_at": dt.datetime.now(dt.UTC).isoformat(timespec="seconds"),
        "platform": f"{platform.system()} {platform.machine()}",
        "scope": "partial" if (chosen or skipped) else "complete",
        "suites": results,
        "failed": failed,
        "skipped": skipped,
        "passed": passed,
        "release_state": "AI_IMPLEMENTED_PENDING_HUMAN_REVIEW",
        "note": (
            "Synthetic fixtures only. Passing proves software determinism and input safety,"
            " not pattern accuracy or fit."
        ),
    }
    pathlib.Path(a.report).write_text(json.dumps(report, indent=2) + "\n")
    n_ok = len(results) - len(failed) - len(skipped)
    verdict = "PASSED" if passed else "FAILED"
    print(f"golden: {verdict} ({n_ok} passed, {len(failed)} failed, {len(skipped)} skipped) → {a.report}")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
