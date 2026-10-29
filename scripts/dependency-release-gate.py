"""Build an offline, reproducible dependency-and-license release gate.

This tool never downloads metadata.  It only reads the checked-in lock files and
inventories plus already-installed Cargo/pnpm metadata.  A stable baseline can
therefore detect a dependency or evidence change before anyone calls an output
distributable.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
import tomllib
from collections import Counter
from pathlib import Path
from typing import Any


SCRIPT = Path(__file__).resolve()
DEFAULT_ROOT = SCRIPT.parents[1]
POLICY_VERSION = "D12-offline-release-gate-v1"
PERMISSIVE_IDS = {
    "0BSD", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "CC0-1.0",
    "ISC", "MIT", "MIT-0", "Unlicense", "Zlib",
}
REVIEW_IDS = {"MPL-2.0", "Unicode-3.0"}
FORBIDDEN_IDS = {"AGPL-3.0-only", "AGPL-3.0-or-later", "GPL-2.0-only", "GPL-3.0-only"}


def digest_bytes(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


def digest(path: Path) -> str:
    return digest_bytes(path.read_bytes())


def canonical(value: Any) -> bytes:
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")


def load_json(path: Path) -> dict[str, Any]:
    return json.loads(path.read_text(encoding="utf-8"))


def relative(root: Path, path: Path) -> str:
    return path.relative_to(root).as_posix()


def input_files(root: Path) -> list[Path]:
    files = [
        root / "Cargo.lock", root / "pnpm-lock.yaml", root / "docs" / "DEPENDENCY_INVENTORY.json",
        root / "docs" / "ANDROID_DEPENDENCY_INVENTORY.json", root / "docs" / "DEPENDENCIES.md", root / "docs" / "decision-log.md",
        root / "package.json", root / "apps" / "desktop-mobile" / "package.json",
        root / "apps" / "desktop-mobile" / "src-tauri" / "gen" / "android" / "build.gradle.kts",
        root / "apps" / "desktop-mobile" / "src-tauri" / "gen" / "android" / "app" / "build.gradle.kts",
        root / "apps" / "desktop-mobile" / "src-tauri" / "gen" / "android" / "settings.gradle",
        root / "apps" / "desktop-mobile" / "src-tauri" / "gen" / "android" / "gradle" / "wrapper" / "gradle-wrapper.properties",
    ]
    files.extend(sorted(root.glob("Cargo.toml")))
    files.extend(sorted(root.glob("crates/*/Cargo.toml")))
    files.extend(sorted(root.glob("apps/*/package.json")))
    files.extend(sorted(root.glob("apps/*/src-tauri/Cargo.toml")))
    return sorted(set(files))


def file_hashes(root: Path) -> tuple[dict[str, str], list[str]]:
    result: dict[str, str] = {"tool:dependency-release-gate.py": digest(SCRIPT)}
    missing: list[str] = []
    for path in input_files(root):
        key = relative(root, path)
        if path.is_file():
            result[key] = digest(path)
        else:
            missing.append(key)
    return result, sorted(missing)


def cargo_manifest_paths(cargo_home: Path, name: str, version: str) -> list[Path]:
    source_root = cargo_home / "registry" / "src"
    if not source_root.is_dir():
        return []
    return sorted(
        candidate for registry in source_root.iterdir() if registry.is_dir()
        if (candidate := registry / f"{name}-{version}" / "Cargo.toml").is_file()
    )


def license_status(expression: str | None) -> str:
    if not expression:
        return "unknown"
    identifiers = set(re.findall(r"[A-Za-z0-9.+-]+", expression))
    if identifiers & FORBIDDEN_IDS and " OR " not in expression:
        return "incompatible"
    if identifiers & REVIEW_IDS or " AND " in expression:
        return "notice_or_terms_review_required"
    if identifiers & PERMISSIVE_IDS:
        return "declared_permissive"
    return "unknown"


def pnpm_integrities(lock_text: str, name: str, version: str) -> list[str]:
    header = re.compile(r"^  ['\"]?" + re.escape(name) + "@" + re.escape(version) + r"(?:[('].*)?['\"]?:\s*$")
    lines = lock_text.splitlines()
    matches: list[str] = []
    for index, line in enumerate(lines):
        if not header.match(line):
            continue
        for candidate in lines[index + 1:index + 8]:
            found = re.search(r"integrity:\s*([^,}\\s]+)", candidate)
            if found:
                matches.append(found.group(1))
                break
    return sorted(set(matches))


def installed_npm_manifests(root: Path) -> dict[tuple[str, str], list[Path]]:
    modules = root / "node_modules" / ".pnpm"
    paths = list(modules.glob("*/node_modules/*/package.json"))
    paths += list(modules.glob("*/node_modules/@*/*/package.json"))
    result: dict[tuple[str, str], list[Path]] = {}
    for path in sorted(paths):
        data = load_json(path)
        if data.get("name") and not data.get("private"):
            result.setdefault((data["name"], data.get("version", "")), []).append(path)
    return result


def make_snapshot(root: Path, cargo_home: Path) -> dict[str, Any]:
    input_hashes, missing_inputs = file_hashes(root)
    inventory = load_json(root / "docs" / "DEPENDENCY_INVENTORY.json")
    android_inventory = load_json(root / "docs" / "ANDROID_DEPENDENCY_INVENTORY.json")
    cargo_lock = root / "Cargo.lock"
    pnpm_lock = root / "pnpm-lock.yaml"
    cargo_packages = tomllib.loads(cargo_lock.read_text(encoding="utf-8"))["package"]
    lock_packages = {(item["name"], item["version"], item.get("source")): item for item in cargo_packages if item.get("source")}
    blockers: list[str] = []
    if missing_inputs:
        blockers.append("required_input_missing")
    if inventory.get("cargo_lock_sha256") != digest(cargo_lock):
        blockers.append("dependency_inventory_cargo_lock_mismatch")
    if inventory.get("pnpm_lock_sha256") != digest(pnpm_lock):
        blockers.append("dependency_inventory_pnpm_lock_mismatch")

    rust: list[dict[str, Any]] = []
    for item in sorted(inventory.get("rust_packages", []), key=lambda value: (value["name"], value["version"], value.get("source", ""))):
        key = (item["name"], item["version"], item.get("source"))
        locked = lock_packages.get(key)
        manifests = cargo_manifest_paths(cargo_home, item["name"], item["version"])
        manifest_hashes = sorted({digest(path) for path in manifests})
        status = license_status(item.get("license") or item.get("license_file"))
        source_status = "registry_checksum_and_manifest_evidence" if locked and locked.get("checksum") and len(manifest_hashes) == 1 else "source_evidence_missing_or_divergent"
        if not locked or locked.get("checksum") != item.get("checksum"):
            blockers.append("rust_lock_or_checksum_mismatch")
        if source_status != "registry_checksum_and_manifest_evidence":
            blockers.append("rust_source_evidence_missing")
        if status == "unknown":
            blockers.append("rust_license_unknown")
        if status == "incompatible":
            blockers.append("rust_license_incompatible")
        if status == "notice_or_terms_review_required":
            blockers.append("rust_license_obligation_review_required")
        rust.append({
            "coordinate": f"{item['name']}@{item['version']}", "source": item.get("source"),
            "registry_checksum": item.get("checksum"), "manifest_sha256": manifest_hashes,
            "declared_license": item.get("license"), "license_file": item.get("license_file"),
            "license_status": status, "source_status": source_status,
        })

    installed = installed_npm_manifests(root)
    lock_text = pnpm_lock.read_text(encoding="utf-8")
    frontend: list[dict[str, Any]] = []
    for item in sorted(inventory.get("installed_npm_packages", []), key=lambda value: (value["name"], value["version"])):
        key = (item["name"], item["version"])
        paths = installed.get(key, [])
        manifest_hashes = sorted({digest(path) for path in paths})
        integrities = pnpm_integrities(lock_text, *key)
        status = license_status(item.get("license"))
        source_status = "pnpm_lock_integrity_and_manifest_evidence" if integrities and len(manifest_hashes) == 1 else "source_evidence_missing_or_divergent"
        if source_status != "pnpm_lock_integrity_and_manifest_evidence":
            blockers.append("frontend_source_evidence_missing")
        if status == "unknown":
            blockers.append("frontend_license_unknown")
        if status == "incompatible":
            blockers.append("frontend_license_incompatible")
        if status == "notice_or_terms_review_required":
            blockers.append("frontend_license_obligation_review_required")
        frontend.append({
            "coordinate": f"{item['name']}@{item['version']}", "pnpm_integrity": integrities,
            "package_json_sha256": manifest_hashes, "declared_license": item.get("license"),
            "license_status": status, "source_status": source_status,
        })

    android_native: list[dict[str, Any]] = []
    android_mlkit: list[dict[str, Any]] = []
    for item in sorted(android_inventory.get("artifacts", []), key=lambda value: (value["group"], value["name"], value["version"])):
        record = {
            "coordinate": f"{item['group']}:{item['name']}:{item['version']}", "filename": item["filename"],
            "artifact_sha256": item["sha256"], "bytes": item["bytes"],
        }
        if "mlkit" in item["group"].lower() or "mlkit" in item["name"].lower():
            record.update({"license_status": "terms_review_required", "source_status": "artifact_hash_with_documented_mlkit_terms_reference"})
            android_mlkit.append(record)
            blockers.append("android_mlkit_terms_review_required")
        else:
            record.update({"license_status": "license_evidence_missing", "source_status": "artifact_hash_only"})
            android_native.append(record)
            blockers.append("android_native_license_evidence_missing")

    if not (root / "LICENSE").is_file():
        blockers.append("project_distribution_license_not_selected")
    if not (root / "docs" / "THIRD_PARTY_NOTICES.md").is_file():
        blockers.append("third_party_notice_bundle_missing")
    blocker_codes = sorted(set(blockers))
    return {
        "format": POLICY_VERSION,
        "offline_only": True,
        "input_sha256": input_hashes,
        "missing_inputs": missing_inputs,
        "categories": {
            "rust": rust,
            "frontend": frontend,
            "android_native": android_native,
            "android_mlkit": android_mlkit,
        },
        "counts": {"rust": len(rust), "frontend": len(frontend), "android_native": len(android_native), "android_mlkit": len(android_mlkit)},
        "blocker_codes": blocker_codes,
        "release_eligible": not blocker_codes,
    }


def protected_snapshot(snapshot: dict[str, Any]) -> dict[str, Any]:
    return {key: value for key, value in snapshot.items() if key != "snapshot_sha256"}


def with_snapshot_hash(snapshot: dict[str, Any]) -> dict[str, Any]:
    result = dict(snapshot)
    result["snapshot_sha256"] = digest_bytes(canonical(result))
    return result


def compare(baseline: dict[str, Any], current: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    claimed = baseline.get("snapshot_sha256")
    if claimed != digest_bytes(canonical(protected_snapshot(baseline))):
        errors.append("baseline_self_hash_mismatch")
    for key in ("format", "input_sha256", "categories", "blocker_codes", "release_eligible"):
        if baseline.get(key) != current.get(key):
            errors.append(f"baseline_changed:{key}")
    return errors


def emit(value: dict[str, Any]) -> None:
    print(json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True))


def main() -> int:
    parser = argparse.ArgumentParser(description="Offline dependency and license evidence release gate")
    parser.add_argument("--root", type=Path, default=DEFAULT_ROOT)
    parser.add_argument("--cargo-home", type=Path, default=Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")))
    parser.add_argument("--baseline", type=Path)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write-baseline", action="store_true")
    action.add_argument("--check-integrity", action="store_true")
    action.add_argument("--verify-release", action="store_true")
    args = parser.parse_args()
    root = args.root.resolve()
    baseline_path = (args.baseline or root / "docs" / "DEPENDENCY_RELEASE_BASELINE.json").resolve()
    current = with_snapshot_hash(make_snapshot(root, args.cargo_home.resolve()))
    if args.write_baseline:
        baseline_path.parent.mkdir(parents=True, exist_ok=True)
        baseline_path.write_bytes(canonical(current) + b"\n")
        emit({"action": "baseline_written", "baseline": str(baseline_path), "release_eligible": current["release_eligible"], "blocker_codes": current["blocker_codes"], "snapshot_sha256": current["snapshot_sha256"]})
        return 0
    if not baseline_path.is_file():
        emit({"action": "baseline_missing", "baseline": str(baseline_path)})
        return 3
    errors = compare(load_json(baseline_path), current)
    report = {"action": "integrity_checked" if args.check_integrity else "release_verified", "baseline": str(baseline_path), "integrity_ok": not errors, "integrity_errors": errors, "release_eligible": current["release_eligible"], "blocker_codes": current["blocker_codes"], "snapshot_sha256": current["snapshot_sha256"]}
    emit(report)
    if errors:
        return 3
    if args.verify_release and not current["release_eligible"]:
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
