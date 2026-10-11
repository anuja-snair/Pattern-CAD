"""Write the committed OpenAPI contract: python -m pattern_api.openapi_export <path>."""

from __future__ import annotations

import json
import sys

from .app import create_app
from .settings import Settings


def render() -> str:
    spec = create_app(Settings()).openapi()
    return json.dumps(spec, indent=2, sort_keys=True, ensure_ascii=False) + "\n"


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "-"
    text = render()
    if out == "-":
        sys.stdout.write(text)
    else:
        with open(out, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
