"""Read-only APK audit using the pinned local Android/LLVM toolchain. No device access."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import zipfile


def digest_file(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def command(*args):
    result = subprocess.run(list(map(str, args)), capture_output=True, timeout=120)
    return result.returncode, result.stdout.decode("utf-8", errors="replace"), result.stderr.decode("utf-8", errors="replace")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apk", required=True, type=Path)
    parser.add_argument("--abi", required=True, choices=["arm64-v8a", "x86_64"])
    parser.add_argument("--expected-certificate", required=True)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit("Evidence already exists; choose a new output path.")
    root = Path(__file__).resolve().parent.parent
    toolchain = root / ".tools/android-sdk/ndk/29.0.14206865/toolchains/llvm/prebuilt/windows-x86_64"
    build_tools = root / ".tools/android-sdk/build-tools/35.0.0"
    java = Path(os.environ.get("JAVA_HOME", "C:/Program Files/Android/Android Studio/jbr")) / "bin/java.exe"
    triple, machine = {"arm64-v8a": ("aarch64-linux-android", "AArch64"), "x86_64": ("x86_64-linux-android", "Advanced Micro Devices X86-64")}[args.abi]
    native = root / f"target/{triple}/debug/libnanfeng_zhitou_app.so"
    ndk_system_libraries = {p.name for p in (toolchain / f"sysroot/usr/lib/{triple}/24").glob("*.so")}
    if not ndk_system_libraries:
        raise SystemExit("API 24 NDK system library catalog missing.")
    errors = []
    libraries = []
    with zipfile.ZipFile(args.apk) as archive:
        members = [info for info in archive.infolist() if info.filename.startswith("lib/") and info.filename.endswith(".so")]
        if not members or len({i.filename for i in members}) != len(members):
            errors.append("Missing or duplicate native entries")
        bundled_names = {Path(i.filename).name for i in members if i.filename.startswith(f"lib/{args.abi}/")}
        for info in members:
            if not re.fullmatch(r"lib/" + re.escape(args.abi) + r"/[^/]+\.so", info.filename):
                errors.append(f"Unexpected ABI/path: {info.filename}")
                continue
            if info.file_size > 1_073_741_824:
                errors.append(f"Native entry exceeds audit bound: {info.filename}")
                continue
            # Feed the member directly to LLVM; no second native-library tree.
            process = subprocess.Popen([str(toolchain / "bin/llvm-readelf.exe"), "--file-header", "--program-headers", "--dynamic", "--wide", "-"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            digest = hashlib.sha256()
            try:
                with archive.open(info) as source:
                    while chunk := source.read(1024 * 1024):
                        digest.update(chunk)
                        process.stdin.write(chunk)
                process.stdin.close()
                process.stdin = None
                output, stderr = process.communicate(timeout=120)
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
            text = output.decode("utf-8", errors="replace")
            loads = [line.split() for line in text.splitlines() if line.strip().startswith("LOAD ")]
            aligned = bool(loads) and all(int(row[-1], 16) >= 16_384 and (int(row[1], 16) - int(row[2], 16)) % 16_384 == 0 for row in loads)
            needed = re.findall(r"Shared library: \[([^\]]+)\]", text)
            missing = sorted(set(needed) - ndk_system_libraries - bundled_names)
            abi_ok = bool(re.search(r"Class:\s+ELF64\s", text) and re.search(r"Machine:\s+" + re.escape(machine) + r"\s", text))
            if process.returncode or not abi_ok or not aligned or missing:
                errors.append(f"ELF/ABI/alignment/dependency check failed: {info.filename}")
            libraries.append({"entry": info.filename, "bytes": info.file_size, "sha256": digest.hexdigest(), "compression": info.compress_type, "elf64ExpectedMachine": abi_ok, "loadAlignments": [row[-1] for row in loads], "elf16kAligned": aligned, "needed": needed, "unresolvedNeeded": missing, "llvmExit": process.returncode, "llvmError": stderr.decode("utf-8", errors="replace")[:1000]})
    main_lib = next((entry for entry in libraries if entry["entry"] == f"lib/{args.abi}/libnanfeng_zhitou_app.so"), None)
    native_sha = digest_file(native)
    if not main_lib or main_lib["sha256"] != native_sha:
        errors.append("APK library does not match current target library")
    signature_exit, signature, signature_error = command(java, "-jar", build_tools / "lib/apksigner.jar", "verify", "--print-certs", args.apk)
    certificates = re.findall(r"Signer #\d+ certificate SHA-256 digest: ([0-9a-fA-F]{64})", signature)
    if signature_exit or certificates != [args.expected_certificate.lower()]:
        errors.append("APK signature/certificate mismatch")
    align_exit, _, align_error = command(build_tools / "zipalign.exe", "-c", "-P", "16", "4", args.apk)
    if align_exit:
        errors.append("APK ZIP 16 KB alignment check failed")
    badging_exit, badging, badging_error = command(build_tools / "aapt2.exe", "dump", "badging", args.apk)
    manifest_exit, manifest, manifest_error = command(build_tools / "aapt2.exe", "dump", "xmltree", "--file", "AndroidManifest.xml", args.apk)
    checks = {
        "package": bool(re.search(r"package: name='com\.nanzhufeng\.zhitou\.poc\.debug'", badging)),
        "minSdk24": any(re.fullmatch(r"(?:minSdkVersion|sdkVersion):'24'", line) for line in badging.splitlines()),
        "targetSdk36": "targetSdkVersion:'36'" in badging,
        "declaredAbi": f"native-code: '{args.abi}'" in badging,
        "allowBackupFalse": bool(re.search(r"android:allowBackup\([^)]*\)=false", manifest)),
        "debuggableTrue": bool(re.search(r"android:debuggable\([^)]*\)=true", manifest)),
        "extractNativeLibsFalse": bool(re.search(r"android:extractNativeLibs\([^)]*\)=false", manifest)),
    }
    if badging_exit or manifest_exit or not all(checks.values()):
        errors.append("Manifest constraint check failed")
    report = {"scope": "Debug APK static audit only; no device/runtime evidence", "apk": str(args.apk), "apkSha256": digest_file(args.apk), "apkBytes": args.apk.stat().st_size, "abi": args.abi, "nativeSha256": native_sha, "libraries": libraries, "signatureExit": signature_exit, "certificateSha256": certificates, "zipalign16kExit": align_exit, "manifestChecks": checks, "toolErrors": [v for v in (signature_error, align_error, badging_error, manifest_error) if v], "passed": not errors, "errors": errors}
    with args.output.open("x", encoding="utf-8") as target:
        json.dump(report, target, ensure_ascii=False, indent=2)
    print(json.dumps({"passed": report["passed"], "nativeLibraries": len(libraries), "errors": errors, "report": str(args.output)}, ensure_ascii=False))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
