"""Offline contracts for the dependency release gate."""
from __future__ import annotations

import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


SCRIPT = Path(__file__).with_name("dependency-release-gate.py")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


class DependencyReleaseGateContracts(unittest.TestCase):
    def make_fixture(self, root: Path) -> Path:
        (root / "docs").mkdir()
        (root / "node_modules" / ".pnpm" / "web@1.0.0" / "node_modules" / "web").mkdir(parents=True)
        (root / "Cargo.lock").write_text(
            "version = 4\n\n[[package]]\nname = \"ok\"\nversion = \"1.0.0\"\n"
            "source = \"registry+https://example.invalid/index\"\nchecksum = \"abc\"\n",
            encoding="utf-8",
        )
        (root / "pnpm-lock.yaml").write_text(
            "lockfileVersion: '9.0'\npackages:\n  'web@1.0.0':\n"
            "    resolution: {integrity: sha512-local-fixture}\n",
            encoding="utf-8",
        )
        (root / "node_modules" / ".pnpm" / "web@1.0.0" / "node_modules" / "web" / "package.json").write_text(
            '{"name":"web","version":"1.0.0","license":"MIT"}\n', encoding="utf-8"
        )
        cargo_home = root / "cargo-home"
        manifest = cargo_home / "registry" / "src" / "fixture" / "ok-1.0.0"
        manifest.mkdir(parents=True)
        (manifest / "Cargo.toml").write_text(
            '[package]\nname="ok"\nversion="1.0.0"\nlicense="MIT"\n', encoding="utf-8"
        )
        inventory = {
            "cargo_lock_sha256": sha256(root / "Cargo.lock"),
            "pnpm_lock_sha256": sha256(root / "pnpm-lock.yaml"),
            "rust_packages": [{
                "name": "ok", "version": "1.0.0", "source": "registry+https://example.invalid/index",
                "checksum": "abc", "license": "MIT", "license_file": None, "manifest_available": True,
            }],
            "installed_npm_packages": [{"name": "web", "version": "1.0.0", "license": "MIT"}],
            "missing_rust_manifests": [],
        }
        (root / "docs" / "DEPENDENCY_INVENTORY.json").write_text(json.dumps(inventory), encoding="utf-8")
        android = {"artifacts": [{
            "group": "example.android", "name": "native", "version": "1.0.0",
            "filename": "native.aar", "bytes": 1, "sha256": "d" * 64,
        }]}
        (root / "docs" / "ANDROID_DEPENDENCY_INVENTORY.json").write_text(json.dumps(android), encoding="utf-8")
        return cargo_home

    def run_gate(self, root: Path, cargo_home: Path, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(root), "--cargo-home", str(cargo_home), *args],
            text=True, capture_output=True, check=False,
        )

    def test_stable_baseline_detects_lock_mutation_and_blocks_release(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            cargo_home = self.make_fixture(root)
            baseline = root / "docs" / "DEPENDENCY_RELEASE_BASELINE.json"
            written = self.run_gate(root, cargo_home, "--baseline", str(baseline), "--write-baseline")
            self.assertEqual(written.returncode, 0, written.stderr)
            snapshot = json.loads(baseline.read_text(encoding="utf-8"))
            self.assertFalse(snapshot["release_eligible"])
            self.assertIn("android_native_license_evidence_missing", snapshot["blocker_codes"])
            self.assertEqual(
                self.run_gate(root, cargo_home, "--baseline", str(baseline), "--check-integrity").returncode,
                0,
            )
            (root / "Cargo.lock").write_text((root / "Cargo.lock").read_text(encoding="utf-8") + "# changed\n", encoding="utf-8")
            changed = self.run_gate(root, cargo_home, "--baseline", str(baseline), "--check-integrity")
            self.assertEqual(changed.returncode, 3, changed.stdout + changed.stderr)

    def test_unknown_license_prevents_release_conclusion(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            cargo_home = self.make_fixture(root)
            inventory_path = root / "docs" / "DEPENDENCY_INVENTORY.json"
            inventory = json.loads(inventory_path.read_text(encoding="utf-8"))
            inventory["rust_packages"][0]["license"] = None
            inventory_path.write_text(json.dumps(inventory), encoding="utf-8")
            baseline = root / "docs" / "DEPENDENCY_RELEASE_BASELINE.json"
            self.assertEqual(self.run_gate(root, cargo_home, "--baseline", str(baseline), "--write-baseline").returncode, 0)
            released = self.run_gate(root, cargo_home, "--baseline", str(baseline), "--verify-release")
            self.assertEqual(released.returncode, 2, released.stdout + released.stderr)
            report = json.loads(released.stdout)
            self.assertIn("rust_license_unknown", report["blocker_codes"])


if __name__ == "__main__":
    unittest.main()
