"""Negative tests for the crate-boundary checker (P1-005).

Run: python3 -m unittest discover -s tools/conformance
"""

import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
CHECK = HERE / "check_crate_boundaries.py"
BASE = (HERE / "crate_boundaries.toml").read_text()


def run(cfg: str) -> subprocess.CompletedProcess:
    with tempfile.NamedTemporaryFile("w", suffix=".toml", delete=False) as f:
        f.write(cfg)
    env = dict(os.environ, CRATE_BOUNDARIES=f.name)
    try:
        return subprocess.run([sys.executable, str(CHECK)], env=env, capture_output=True, text=True)
    finally:
        os.unlink(f.name)


class BoundaryCheckerTest(unittest.TestCase):
    def test_committed_boundaries_pass(self):
        r = run(BASE)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_disallowed_internal_edge_fails(self):
        cfg = BASE.replace(
            '[crates.pattern_geometry]\ninternal = ["pattern_domain"]',
            "[crates.pattern_geometry]\ninternal = []",
        )
        r = run(cfg)
        self.assertEqual(r.returncode, 1)
        self.assertIn(
            "pattern_geometry: internal dependency 'pattern_domain' not allowed", r.stdout
        )

    def test_disallowed_external_fails(self):
        cfg = BASE.replace(
            'external = ["serde", "serde_json", "uuid", "thiserror"]',
            'external = ["serde", "serde_json", "thiserror"]',
        )
        r = run(cfg)
        self.assertEqual(r.returncode, 1)
        self.assertIn("external dependency 'uuid' not allowed", r.stdout)

    def test_undeclared_crate_fails(self):
        cfg = BASE.replace("[crates.pattern_marker]", "[crates.pattern_marker_renamed]")
        r = run(cfg)
        self.assertEqual(r.returncode, 1)
        self.assertIn("pattern_marker: not declared", r.stdout)


if __name__ == "__main__":
    unittest.main()
