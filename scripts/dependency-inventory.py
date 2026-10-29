"""Record installed package license declarations; not a legal or security audit."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    registries = sorted((cargo_home / "registry" / "src").glob("*"))
    packages = tomllib.loads((ROOT / "Cargo.lock").read_text("utf-8"))["package"]
    rust = []
    for package in packages:
        if not package.get("source"):
            continue
        manifest = next((directory / f"{package['name']}-{package['version']}" / "Cargo.toml"
                         for directory in registries
                         if (directory / f"{package['name']}-{package['version']}" / "Cargo.toml").exists()), None)
        metadata = tomllib.loads(manifest.read_text("utf-8"))["package"] if manifest else {}
        rust.append({"name": package["name"], "version": package["version"],
                     "checksum": package.get("checksum"), "source": package["source"],
                     "license": metadata.get("license"), "license_file": metadata.get("license-file"),
                     "manifest_available": manifest is not None})
    npm = {}
    modules = ROOT / "node_modules" / ".pnpm"
    manifests = list(modules.glob("*/node_modules/*/package.json"))
    manifests += list(modules.glob("*/node_modules/@*/*/package.json"))
    for manifest in manifests:
        metadata = json.loads(manifest.read_text("utf-8"))
        if metadata.get("name") and not metadata.get("private"):
            key = (metadata["name"], metadata["version"])
            npm[key] = {"name": key[0], "version": key[1], "license": metadata.get("license")}
    missing = [f"{item['name']}@{item['version']}" for item in rust if not item["manifest_available"]]
    output = {"scope": "Downloaded Cargo manifests and installed pnpm package manifests; bundled native licenses require separate notices.",
              "cargo_lock_sha256": digest(ROOT / "Cargo.lock"),
              "pnpm_lock_sha256": digest(ROOT / "pnpm-lock.yaml"),
              "rust_packages": rust, "installed_npm_packages": [npm[key] for key in sorted(npm)],
              "missing_rust_manifests": missing}
    destination = ROOT / "docs" / "DEPENDENCY_INVENTORY.json"
    destination.write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n", "utf-8")
    print(json.dumps({"rust_packages": len(rust), "installed_npm_packages": len(npm),
                      "missing_rust_manifests": len(missing),
                      "missing_license_declarations": sum(not item["license"] and not item["license_file"] for item in rust)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
