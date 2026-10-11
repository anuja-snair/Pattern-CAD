#!/usr/bin/env python3
"""Contract gate (P1-010; FND-080/120; Phase 1 CI items 1 and 5).

Checks:
 1. Every JSON Schema under contracts/ is a valid Draft 2020-12 schema whose $id
    is unique and ends with its file name.
 2. Fixtures under fixtures/contracts/<schema-stem>/{valid,invalid}/*.json pass
    or fail validation as their folder states (format assertions enabled).
 3. contracts/openapi/openapi.json equals the OpenAPI generated from the code
    (generated-contract drift). Skipped with --no-openapi.
Exit 0 = pass, 1 = failure.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys

from jsonschema import Draft202012Validator, FormatChecker
from jsonschema.exceptions import SchemaError
from referencing import Registry, Resource

ROOT = pathlib.Path(__file__).resolve().parents[2]


def load_schemas(errors: list[str]) -> dict[str, dict]:
    schemas: dict[str, dict] = {}
    ids: dict[str, str] = {}
    for path in sorted((ROOT / "contracts").rglob("*.schema.json")):
        rel = path.relative_to(ROOT).as_posix()
        try:
            schema = json.loads(path.read_text(encoding="utf-8"))
            Draft202012Validator.check_schema(schema)
        except (json.JSONDecodeError, SchemaError) as exc:
            errors.append(f"{rel}: invalid schema: {str(exc).splitlines()[0]}")
            continue
        if schema.get("$schema") != "https://json-schema.org/draft/2020-12/schema":
            errors.append(f"{rel}: must declare Draft 2020-12")
        sid = schema.get("$id", "")
        if not sid.endswith("/" + path.name):
            errors.append(f"{rel}: $id must end with /{path.name}")
        if sid in ids:
            errors.append(f"{rel}: duplicate $id also used by {ids[sid]}")
        ids[sid] = rel
        schemas[path.name.removesuffix(".schema.json")] = schema
    return schemas


def registry_for(schemas: dict[str, dict]) -> Registry:
    """Resolve cross-file $ref by $id locally (never over the network)."""
    return Registry().with_resources(
        (s["$id"], Resource.from_contents(s)) for s in schemas.values() if "$id" in s
    )


def check_fixtures(schemas: dict[str, dict], errors: list[str]) -> int:
    checked = 0
    registry = registry_for(schemas)
    base = ROOT / "fixtures" / "contracts"
    for folder in sorted(p for p in base.iterdir() if p.is_dir()) if base.exists() else []:
        schema = schemas.get(folder.name)
        if schema is None:
            errors.append(f"fixtures/contracts/{folder.name}: no schema named {folder.name}")
            continue
        validator = Draft202012Validator(
            schema, format_checker=FormatChecker(), registry=registry
        )
        for expect in ("valid", "invalid"):
            for fx in sorted((folder / expect).glob("*.json")):
                checked += 1
                rel = fx.relative_to(ROOT).as_posix()
                errs = list(validator.iter_errors(json.loads(fx.read_text(encoding="utf-8"))))
                if expect == "valid" and errs:
                    errors.append(f"{rel}: expected valid, got: {errs[0].message}")
                if expect == "invalid" and not errs:
                    errors.append(f"{rel}: expected invalid but it validated")
    return checked


def check_openapi(errors: list[str]) -> None:
    sys.path.insert(0, str(ROOT / "services" / "api" / "src"))
    from pattern_api.openapi_export import render

    committed = (ROOT / "contracts" / "openapi" / "openapi.json").read_text(encoding="utf-8")
    if render() != committed:
        errors.append(
            "contracts/openapi/openapi.json is stale: run "
            "`uv run python -m pattern_api.openapi_export contracts/openapi/openapi.json`"
        )


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--no-openapi", action="store_true")
    args = ap.parse_args()
    errors: list[str] = []
    schemas = load_schemas(errors)
    fixtures = check_fixtures(schemas, errors)
    if not args.no_openapi:
        check_openapi(errors)
    for e in errors:
        print(f"CONTRACT ERROR: {e}")
    status = "FAIL" if errors else "PASS"
    print(f"{len(schemas)} schemas, {fixtures} fixtures, openapi drift checked: {status}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
