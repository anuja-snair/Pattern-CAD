#!/usr/bin/env python3
"""Backup/restore drill helper for the private edition (P1-058). Stdlib only.

  drill.py create-project --base http://127.0.0.1:8080 --tenant <id>        (prints the project id)
  drill.py seed   --base http://127.0.0.1:8080 --tenant <id> --project <id> --package <file.pattx> --out state.json
  drill.py verify --base http://127.0.0.1:8080 --tenant <id> --state state.json
  drill.py evaluation --base http://127.0.0.1:8080 --tenant <id> --drafts fixtures/drafts

`evaluation` (SPIKE-004) acts exactly as the bundled web UI does on an evaluation
install: it reads the published identity, checks it names the expected
organisation, creates a project, reads a garment description and drafts the
pattern with the catalogue's example values.

`seed` creates a project, uploads a verified revision and submits it (evaluation
mode identity headers). `verify` checks, after a restore, that the same project,
revision, status and byte-identical artifact are served.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
import urllib.error
import urllib.request
import uuid

ACTOR = "00000000-0000-4000-8000-0000000000a1"


def call(
    base: str, tenant: str, method: str, path: str, body: bytes | None = None, headers: dict[str, str] | None = None
):  # type: ignore[no-untyped-def]
    h = {"X-Tenant-Id": tenant, "X-Actor-Id": ACTOR, "X-Roles": "pattern_maker,viewer", **(headers or {})}
    req = urllib.request.Request(base + path, data=body, method=method, headers=h)  # noqa: S310 - drill against a local URL
    try:
        with urllib.request.urlopen(req, timeout=60) as r:  # noqa: S310
            return r.status, r.read()
    except urllib.error.HTTPError as e:
        return e.code, e.read()


def create_project(a: argparse.Namespace) -> int:
    body = json.dumps({"name": "Drill", "garment_family": "trouser", "synthetic": True}).encode()
    s, b = call(a.base, a.tenant, "POST", "/v1/projects", body, {"Content-Type": "application/json"})
    assert s == 201, b
    print(json.loads(b)["project_id"])
    return 0


def seed(a: argparse.Namespace) -> int:
    pid = a.project
    data = open(a.package, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    s, b = call(
        a.base,
        a.tenant,
        "POST",
        f"/v1/projects/{pid}/revisions",
        data,
        {"Content-Type": "application/vnd.pattern-cad.pattx", "X-Content-SHA256": sha},
    )
    assert s == 201, b
    rid = json.loads(b)["revision_id"]
    s, b = call(
        a.base,
        a.tenant,
        "POST",
        f"/v1/projects/{pid}/revisions/{rid}/transitions",
        json.dumps({"to": "submitted", "artifact_sha256": sha}).encode(),
        {"Content-Type": "application/json", "Idempotency-Key": uuid.uuid4().hex},
    )
    assert s == 200, b
    json.dump({"project_id": pid, "revision_id": rid, "sha256": sha, "status": "submitted"}, open(a.out, "w"))
    print(json.dumps({"seeded": pid, "revision": rid}))
    return 0


def verify(a: argparse.Namespace) -> int:
    st = json.load(open(a.state))
    s, b = call(a.base, a.tenant, "GET", f"/v1/projects/{st['project_id']}/revisions")
    assert s == 200, b
    revs = {r["revision_id"]: r for r in json.loads(b)}
    r = revs.get(st["revision_id"])
    assert r is not None and r["status"] == st["status"] and r["artifact_sha256"] == st["sha256"], revs
    s, data = call(a.base, a.tenant, "GET", f"/v1/projects/{st['project_id']}/revisions/{st['revision_id']}/artifact")
    assert s == 200 and hashlib.sha256(data).hexdigest() == st["sha256"], s
    print(json.dumps({"verified": st["revision_id"], "sha256": st["sha256"]}))
    return 0


def evaluation(a: argparse.Namespace) -> int:
    with urllib.request.urlopen(a.base + "/v1/evaluation/identity", timeout=30) as r:  # noqa: S310
        ident = json.loads(r.read())
    assert ident["tenant_id"] == a.tenant, "evaluation identity names a different organisation"
    hdr = {"X-Actor-Id": ident["actor_id"], "X-Roles": ident["roles"], "Content-Type": "application/json"}

    def ui(method: str, path: str, body: object) -> dict[str, object]:
        s, b = call(a.base, a.tenant, method, path, json.dumps(body).encode(), hdr)
        assert s in (200, 201), (path, s, b[:300])
        out: dict[str, object] = json.loads(b)
        return out

    pid = ui("POST", "/v1/projects", {"name": "Evaluation drill", "garment_family": "skirt"})["project_id"]
    text = "A four gore skirt please: waist 60 cm, full length 50 cm, seat 92 cm, belt width 4 cm."
    intake = ui("POST", f"/v1/projects/{pid}/assistant/garment-intake", {"text": text})
    draft = intake["draft"]
    assert isinstance(draft, dict) and draft["draft_id"] == "zarapkar_four_gore_skirt", intake
    example = json.load(open(f"{a.drafts}/zarapkar_four_gore_skirt/inputs_book_example.json"))
    req = {
        "draft_id": draft["draft_id"],
        "measurements_mm": example["measurements_mm"],
        "params_mm": example["params_mm"],
        "confirmed": True,
    }
    result = ui("POST", f"/v1/projects/{pid}/patterns/draft", req)
    pkg = result["package"]
    assert isinstance(pkg, dict) and len(str(pkg["sha256"])) == 64, result
    assert "<svg" in str(result["svg"])
    print(json.dumps({"evaluation_draft": draft["draft_id"], "sha256": pkg["sha256"]}))
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("create-project")
    for f in ("--base", "--tenant"):
        p.add_argument(f, required=True)
    p = sub.add_parser("seed")
    for f in ("--base", "--tenant", "--project", "--package", "--out"):
        p.add_argument(f, required=True)
    p = sub.add_parser("verify")
    for f in ("--base", "--tenant", "--state"):
        p.add_argument(f, required=True)
    p = sub.add_parser("evaluation")
    for f in ("--base", "--tenant", "--drafts"):
        p.add_argument(f, required=True)
    a = ap.parse_args()
    cmds = {"create-project": create_project, "seed": seed, "verify": verify, "evaluation": evaluation}
    return cmds[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())
