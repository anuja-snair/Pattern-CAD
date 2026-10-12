"""Phase 1 adversarial corpus for the kernel CLI (P1-059).

Every case is generated deterministically from committed synthetic fixtures (no
hostile binaries are committed) and run against `pattern-kernel` under a memory
ceiling and a wall-clock limit. A case passes only if the kernel:

* terminates within the time limit (no hang) and under the memory ceiling,
* does not panic (exit 101) or die from a signal,
* prints one JSON document on stdout, and
* reaches the expected outcome (normally: refuses with exit 2 and a reason).

Usage: python tools/golden/adversarial.py --kernel target/debug/pattern-kernel [--json out.json]
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import zipfile
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "fixtures"
BASE_PATTX = FIX / "mock_trouser" / "mock_trouser_phase1.pattx"
TIME_LIMIT_S = 20.0
MEMORY_LIMIT_BYTES = 1 << 30  # 1 GiB address-space ceiling (POSIX only)
FRONT = "pieces/1f39465a-f552-553f-b2f1-6db897c0c28c.json"


@dataclass
class Case:
    case_id: str
    category: str
    description: str
    build: Callable[[pathlib.Path], list[str]]
    # Predicate over (exit code, parsed stdout) — True if the outcome is acceptable.
    expect: Callable[[int, Any], bool]
    expectation: str
    result: dict[str, Any] = field(default_factory=dict)


# ---------------------------------------------------------------- pattx helpers


def _entries() -> dict[str, bytes]:
    with zipfile.ZipFile(BASE_PATTX) as z:
        return {n: z.read(n) for n in z.namelist()}


def _pack(entries: dict[str, bytes], *, resign: bool = True, extra: list[tuple[str, bytes]] | None = None) -> bytes:
    """Re-pack entries; with resign=True the manifest digests/sizes are made consistent."""
    entries = dict(entries)
    if resign:
        m = json.loads(entries["manifest.json"])
        for e in m["entries"]:
            if e["path"] in entries:
                body = entries[e["path"]]
                e["sha256"] = hashlib.sha256(body).hexdigest()
                e["size_bytes"] = len(body)
        entries["manifest.json"] = json.dumps(m, separators=(",", ":")).encode()
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_STORED) as z:
        for name, body in entries.items():
            z.writestr(name, body)
        for name, body in extra or []:
            z.writestr(name, body)
    return buf.getvalue()


def _mutate_front(fn: Callable[[dict[str, Any]], None]) -> bytes:
    e = _entries()
    piece = json.loads(e[FRONT])
    fn(piece)
    e[FRONT] = json.dumps(piece, separators=(",", ":")).encode()
    return _pack(e)


def _write(d: pathlib.Path, name: str, data: bytes) -> str:
    p = d / name
    p.write_bytes(data)
    return str(p)


def _verify(name: str, data: Callable[[], bytes]) -> Callable[[pathlib.Path], list[str]]:
    return lambda d: ["verify", _write(d, name, data())]


def _dxf(name: str, data: Callable[[], bytes], units: str | None = "mm") -> Callable[[pathlib.Path], list[str]]:
    return lambda d: ["dxf-inspect", _write(d, name, data())] + ([units] if units else [])


def _plan(name: str, data: Callable[[], bytes]) -> Callable[[pathlib.Path], list[str]]:
    return lambda d: ["validate-plan-synthetic", _write(d, name, data())]


DRAFT_DIR = FIX / "drafts" / "zarapkar_pleated_pants"


def _draft(
    name: str, src: Callable[[], bytes], inputs: Callable[[], bytes] | None = None
) -> Callable[[pathlib.Path], list[str]]:
    def build(d: pathlib.Path) -> list[str]:
        data = inputs() if inputs else (DRAFT_DIR / "inputs_book_example.json").read_bytes()
        return [
            "draft",
            _write(d, name + ".draft", src()),
            _write(d, name + ".json", data),
            "--out",
            str(d / (name + ".pattx")),
        ]

    return build


def _proto() -> bytes:
    return (DRAFT_DIR / "pleated_pants.draft").read_bytes()


def _zip_bomb() -> bytes:
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("manifest.json", b"{}")
        with z.open("model.json", "w") as w:  # 512 MiB of zeros, ~0.5 MiB compressed
            chunk = b"\0" * (1 << 20)
            for _ in range(512):
                w.write(chunk)
    return buf.getvalue()


def _many_entries() -> bytes:
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_STORED) as z:
        for i in range(70_000):
            z.writestr(f"pieces/{i}.json", b"{}")
    return buf.getvalue()


def _set_first_anchor(value: Any) -> Callable[[dict[str, Any]], None]:
    def f(p: dict[str, Any]) -> None:
        p["anchors"][0]["position"]["x_mm"] = value

    return f


def _dup_anchor(p: dict[str, Any]) -> None:
    p["anchors"][1]["anchor_id"] = p["anchors"][0]["anchor_id"]


# ---------------------------------------------------------------- dxf helpers


def _deep_plan() -> bytes:
    """Valid plan whose alteration parameter value is nested 100,000 levels deep."""
    plan = json.loads((FIX / "mock_trouser" / "generation" / "plan.json").read_bytes())
    plan["alterations"][0]["parameters"] = {"shift": "__DEEP__"}
    return json.dumps(plan).encode().replace(b'"__DEEP__"', b"[" * 100_000 + b"]" * 100_000)


def _dxf_lines(n: int, coord: str = "10.0") -> bytes:
    body = ["0", "SECTION", "2", "ENTITIES"]
    for i in range(n):
        body += ["0", "LINE", "8", "0", "10", coord, "20", str(i), "11", "1.0", "21", str(i)]
    body += ["0", "ENDSEC", "0", "EOF"]
    return ("\n".join(body) + "\n").encode()


# ---------------------------------------------------------------- expectations


def refused(code: int, out: Any) -> bool:
    return (
        code == 2
        and isinstance(out, dict)
        and (out.get("ok") is False or "error" in out or out.get("importable") is False or out.get("valid") is False)
    )


def not_production(code: int, out: Any) -> bool:
    """Either refused, or accepted only as a non-candidate with blocking findings."""
    if refused(code, out):
        return True
    prod = (out or {}).get("package", {}).get("production") if isinstance(out, dict) else None
    return code == 0 and isinstance(prod, dict) and prod.get("candidate") is False and bool(prod.get("blocking"))


REFUSE = "exit 2 with a structured refusal"
NOT_PROD = "refused, or saveable but not a production candidate (blocking findings)"


def cases() -> list[Case]:
    inv = FIX / "mock_trouser" / "invalid"
    c: list[Case] = [
        # .pattx container
        Case("pattx.empty", "container", "Empty file", _verify("empty.pattx", lambda: b""), refused, REFUSE),
        Case(
            "pattx.garbage",
            "container",
            "Random bytes",
            _verify("garbage.pattx", lambda: hashlib.sha512(b"x").digest() * 64),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.truncated",
            "container",
            "Valid package truncated to half",
            _verify("trunc.pattx", lambda: BASE_PATTX.read_bytes()[: BASE_PATTX.stat().st_size // 2]),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.checksum",
            "integrity",
            "Entry bytes do not match manifest",
            _verify("cs.pattx", lambda: (inv / "checksum_mismatch.pattx").read_bytes()),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.unsigned_edit",
            "integrity",
            "Coordinate edited without updating the manifest",
            _verify(
                "edit.pattx",
                lambda: _pack(
                    {**_entries(), FRONT: _entries()[FRONT].replace(b'"x_mm":10.0', b'"x_mm":11.0', 1)}, resign=False
                ),
            ),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.traversal",
            "container",
            "Entry name with ../ path traversal",
            _verify("trav.pattx", lambda: _pack(_entries(), extra=[("../escape.json", b"{}")])),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.absolute",
            "container",
            "Absolute entry path",
            _verify("abs.pattx", lambda: _pack(_entries(), extra=[("/etc/escape.json", b"{}")])),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.unlisted",
            "integrity",
            "Entry not listed in the manifest",
            _verify("unl.pattx", lambda: _pack(_entries(), extra=[("pieces/extra.json", b"{}")])),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.missing",
            "integrity",
            "Manifest lists an entry that is absent",
            _verify("miss.pattx", lambda: _pack({k: v for k, v in _entries().items() if k != FRONT}, resign=False)),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.zip_bomb",
            "resource",
            "512 MiB entry compressed to ~0.5 MiB",
            _verify("bomb.pattx", _zip_bomb),
            refused,
            REFUSE,
        ),
        Case("pattx.many_entries", "resource", "70,000 entries", _verify("many.pattx", _many_entries), refused, REFUSE),
        Case(
            "pattx.deep_json",
            "parser",
            "Piece anchor list nested 100,000 levels",
            _verify(
                "deep.pattx",
                lambda: _pack(
                    {
                        **_entries(),
                        FRONT: _entries()[FRONT]
                        .replace(b'"anchors":[', b'"anchors":' + b"[" * 100_000, 1)
                        .replace(b'],"', b"]" * 100_000 + b',"', 1),
                    }
                ),
            ),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.nan",
            "numeric",
            "Coordinate is the token NaN",
            _verify(
                "nan.pattx",
                lambda: _pack({**_entries(), FRONT: _entries()[FRONT].replace(b'"x_mm":10.0', b'"x_mm":NaN', 1)}),
            ),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.overflow",
            "numeric",
            "Coordinate 1e400 (overflows f64)",
            _verify(
                "ovf.pattx",
                lambda: _pack({**_entries(), FRONT: _entries()[FRONT].replace(b'"x_mm":10.0', b'"x_mm":1e400', 1)}),
            ),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.huge_coord",
            "numeric",
            "Coordinate 1e300 mm",
            _verify("huge.pattx", lambda: _mutate_front(_set_first_anchor(1e300))),
            not_production,
            NOT_PROD,
        ),
        Case(
            "pattx.string_coord",
            "schema",
            "Coordinate given as a string",
            _verify("str.pattx", lambda: _mutate_front(_set_first_anchor("10.0"))),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.dup_anchor",
            "model",
            "Two anchors share one ID",
            _verify("dup.pattx", lambda: _mutate_front(_dup_anchor)),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.open_loop",
            "model",
            "Sew perimeter not closed",
            _verify("open.pattx", lambda: (inv / "open_loop.pattx").read_bytes()),
            refused,
            REFUSE,
        ),
        Case(
            "pattx.self_intersection",
            "model",
            "Self-intersecting perimeter",
            _verify("si.pattx", lambda: (inv / "self_intersection.pattx").read_bytes()),
            not_production,
            NOT_PROD,
        ),
        # DXF
        Case(
            "dxf.binary",
            "parser",
            "Binary DXF sentinel",
            _dxf("bin.dxf", lambda: b"AutoCAD Binary DXF\r\n\x1a\x00" + b"\0" * 64),
            refused,
            REFUSE,
        ),
        Case(
            "dxf.truncated",
            "parser",
            "Section without EOF",
            _dxf("trunc.dxf", lambda: b"0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n"),
            refused,
            REFUSE,
        ),
        Case(
            "dxf.bad_group_code",
            "parser",
            "Non-numeric group code",
            _dxf("gc.dxf", lambda: b"zero\nSECTION\n0\nEOF\n"),
            refused,
            REFUSE,
        ),
        Case("dxf.nan", "numeric", "Coordinate NaN", _dxf("nan.dxf", lambda: _dxf_lines(1, "NaN")), refused, REFUSE),
        Case(
            "dxf.inf", "numeric", "Coordinate 1e400", _dxf("inf.dxf", lambda: _dxf_lines(1, "1e400")), refused, REFUSE
        ),
        Case(
            "dxf.no_units",
            "policy",
            "No $INSUNITS and no operator units",
            _dxf("nounits.dxf", lambda: _dxf_lines(3), units=None),
            refused,
            REFUSE,
        ),
        Case(
            "dxf.entity_flood",
            "resource",
            "300,000 LINE entities",
            _dxf("flood.dxf", lambda: _dxf_lines(300_000)),
            refused,
            REFUSE,
        ),
        # Drafts (SPIKE-001)
        Case(
            "draft.line_flood",
            "resource",
            "Draft with 100,000 lines",
            _draft("flood", lambda: b"let z = 1mm\n" * 100_000),
            refused,
            REFUSE,
        ),
        Case(
            "draft.oversize",
            "resource",
            "Draft source of 1 MiB",
            _draft("big", lambda: b"#" * (1 << 20)),
            refused,
            REFUSE,
        ),
        Case(
            "draft.deep_expression",
            "parser",
            "Expression nested 150 levels",
            _draft(
                "deep",
                lambda: _proto().replace(
                    b"let seat_angle = 2.5cm", b"let seat_angle = " + b"(" * 150 + b"2.5cm" + b")" * 150
                ),
            ),
            refused,
            REFUSE,
        ),
        Case(
            "draft.numeric_overflow",
            "numeric",
            "Values multiply past f64 range (1e450 mm)",
            _draft(
                "overflow",
                lambda: _proto().replace(
                    b"let seat_angle = 2.5cm", b"let k = 1" + b"0" * 150 + b"\nlet seat_angle = k * k * k * 1mm"
                ),
            ),
            refused,
            REFUSE,
        ),
        Case(
            "draft.production_status",
            "policy",
            "Draft claims production status",
            _draft("prod", lambda: _proto().replace(b"status internal_prototype", b"status production")),
            refused,
            REFUSE,
        ),
        Case(
            "draft.forward_reference",
            "model",
            "Point used before it is defined",
            _draft("fwd", lambda: _proto().replace(b"point p0 = origin", b"point p0 = midpoint p1 p2")),
            refused,
            REFUSE,
        ),
        Case(
            "draft.allowance_overrun",
            "model",
            "Seam allowance (5 m) wider than the piece",
            _draft("overrun", lambda: _proto().replace(b"let seam_allowance = 1cm", b"let seam_allowance = 5000mm")),
            refused,
            REFUSE,
        ),
        Case(
            "draft.allowance_gap",
            "model",
            "One outline edge left without an allowance",
            _draft("gap", lambda: _proto().replace(b"  allowance p17 p18 hem_inturn added\n", b"")),
            refused,
            REFUSE,
        ),
        Case(
            "draft.inputs_not_number",
            "schema",
            "Measurement given as 1e999 (not representable)",
            _draft(
                "inf", _proto, lambda: (DRAFT_DIR / "inputs_book_example.json").read_bytes().replace(b"920", b"1e999")
            ),
            refused,
            REFUSE,
        ),
        Case(
            "draft.inputs_oversize",
            "resource",
            "Inputs file of 1 MiB",
            _draft("biginputs", _proto, lambda: b" " * (1 << 20)),
            refused,
            REFUSE,
        ),
        # Plans
        Case(
            "plan.coordinates",
            "ai_firewall",
            "Plan smuggles coordinates",
            _plan("coords.json", lambda: (inv / "plan_with_coordinates.json").read_bytes()),
            refused,
            REFUSE,
        ),
        Case("plan.deep_json", "parser", "Plan nested 100,000 levels", _plan("deep.json", _deep_plan), refused, REFUSE),
        Case(
            "plan.not_json",
            "parser",
            "Plan is not JSON",
            _plan("bad.json", lambda: b"\xff\xfe not json"),
            refused,
            REFUSE,
        ),
    ]
    return c


def _limits() -> None:  # pragma: no cover - runs in the child
    try:
        import resource

        resource.setrlimit(resource.RLIMIT_AS, (MEMORY_LIMIT_BYTES, MEMORY_LIMIT_BYTES))
    except (ImportError, ValueError, OSError):
        pass


def run(kernel: str) -> dict[str, Any]:
    results = []
    with tempfile.TemporaryDirectory(prefix="pcad-adv-") as tmp:
        d = pathlib.Path(tmp)
        for case in cases():
            args = case.build(d)
            t0 = time.monotonic()
            status, code, out, note = "failed", None, None, ""
            try:
                p = subprocess.run(
                    [kernel, *args],
                    capture_output=True,
                    timeout=TIME_LIMIT_S,
                    preexec_fn=_limits if os.name == "posix" else None,  # noqa: PLW1509
                    check=False,
                )
                code = p.returncode
                try:
                    out = json.loads(p.stdout.decode("utf-8"))
                except (UnicodeDecodeError, json.JSONDecodeError):
                    note = "stdout is not one JSON document"
                if code is not None and code < 0:
                    note = f"killed by signal {-code}"
                elif code == 101:
                    note = "panic"
                elif not note:
                    status = "passed" if case.expect(code, out) else "failed"
                    if status == "failed":
                        note = "unexpected outcome"
            except subprocess.TimeoutExpired:
                note = f"exceeded {TIME_LIMIT_S:.0f}s"
            reason = None
            if isinstance(out, dict):
                reason = out.get("error") or out.get("reason") or out.get("parse_error")
                if reason is None and out.get("errors"):
                    reason = out["errors"][0]
                if reason is None and out.get("ambiguities"):
                    reason = ", ".join(a.get("code", "?") for a in out["ambiguities"] if a.get("blocking"))
                if reason is None and isinstance(out.get("package"), dict):
                    reason = "production candidate: " + str(out["package"].get("production", {}).get("candidate"))
            results.append(
                {
                    "case_id": case.case_id,
                    "category": case.category,
                    "description": case.description,
                    "expectation": case.expectation,
                    "status": status,
                    "exit_code": code,
                    "seconds": round(time.monotonic() - t0, 3),
                    "reason": (str(reason)[:200] if reason is not None else None),
                    "note": note or None,
                }
            )
    failed = [r for r in results if r["status"] != "passed"]
    return {
        "schema_version": "adversarial-report/0.1",
        "time_limit_s": TIME_LIMIT_S,
        "memory_limit_bytes": MEMORY_LIMIT_BYTES if os.name == "posix" else None,
        "cases": results,
        "total": len(results),
        "failed": len(failed),
        "passed": not failed,
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--kernel", required=True)
    ap.add_argument("--json")
    a = ap.parse_args(argv)
    report = run(a.kernel)
    for r in report["cases"]:
        mark = "ok  " if r["status"] == "passed" else "FAIL"
        print(
            f"{mark} {r['case_id']:<26} exit={r['exit_code']} {r['seconds']:>6}s {r['note'] or ''} {r['reason'] or ''}"[
                :200
            ]
        )
    print(f"adversarial: {report['total'] - report['failed']}/{report['total']} passed")
    if a.json:
        pathlib.Path(a.json).write_text(json.dumps(report, indent=2) + "\n")
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
