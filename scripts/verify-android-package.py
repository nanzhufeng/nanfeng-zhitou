"""Read-only APK audit using the pinned local Android/LLVM toolchain. No device access."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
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
    parser.add_argument("--release", action="store_true", help="Audit formal package and release native library")
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit("Evidence already exists; choose a new output path.")
    root = Path(__file__).resolve().parent.parent
    windows = sys.platform == "win32"
    suffix = ".exe" if windows else ""
    sdk = Path(os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or (root / ".tools/android-sdk" if windows else Path.home() / "Library/Android/sdk"))
    ndks = sorted((sdk / "ndk").glob("*"), key=lambda p: tuple(int(v) for v in p.name.split(".") if v.isdigit()))
    ndk = Path(os.environ["NDK_HOME"]) if os.environ.get("NDK_HOME") else ndks[-1] if ndks else None
    if ndk is None:
        raise SystemExit("Local Android NDK missing; no tools will be installed.")
    toolchain = ndk / "toolchains/llvm/prebuilt" / ("windows-x86_64" if windows else "darwin-x86_64" if sys.platform == "darwin" else "linux-x86_64")
    versions = sorted((sdk / "build-tools").glob("*"), key=lambda p: tuple(int(v) for v in p.name.split(".") if v.isdigit()))
    if not versions:
        raise SystemExit("Local Android build-tools missing.")
    build_tools = versions[-1]
    java = Path(os.environ.get("JAVA_HOME") or ("C:/Program Files/Android/Android Studio/jbr" if windows else "/Applications/Android Studio.app/Contents/jbr/Contents/Home")) / "bin" / ("java" + suffix)
    triple, machine = {"arm64-v8a": ("aarch64-linux-android", "AArch64"), "x86_64": ("x86_64-linux-android", "Advanced Micro Devices X86-64")}[args.abi]
    target = Path(os.environ.get("CARGO_TARGET_DIR") or (root / "target" if windows else Path.home() / "Library/Caches/nanfeng-zhitou/target"))
    native = target / triple / ("release" if args.release else "debug") / "libnanfeng_zhitou_app.so"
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
            process = subprocess.Popen([str(toolchain / "bin" / ("llvm-readelf" + suffix)), "--file-header", "--program-headers", "--dynamic", "--wide", "-"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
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
    align_exit, _, align_error = command(build_tools / ("zipalign" + suffix), "-c", "-P", "16", "4", args.apk)
    if align_exit:
        errors.append("APK ZIP 16 KB alignment check failed")
    badging_exit, badging, badging_error = command(build_tools / ("aapt2" + suffix), "dump", "badging", args.apk)
    manifest_exit, manifest, manifest_error = command(build_tools / ("aapt2" + suffix), "dump", "xmltree", "--file", "AndroidManifest.xml", args.apk)
    expected_package = "com.nanzhufeng.zhitou.poc" + ("" if args.release else ".debug")
    debuggable = bool(re.search(r"android:debuggable\([^)]*\)=true", manifest))
    checks = {
        "package": f"package: name='{expected_package}'" in badging,
        "minSdk24": any(re.fullmatch(r"(?:minSdkVersion|sdkVersion):'24'", line) for line in badging.splitlines()),
        "targetSdk36": "targetSdkVersion:'36'" in badging,
        "declaredAbi": f"native-code: '{args.abi}'" in badging,
        "allowBackupFalse": bool(re.search(r"android:allowBackup\([^)]*\)=false", manifest)),
        "debuggableExpected": debuggable == (not args.release),
        "extractNativeLibsFalse": bool(re.search(r"android:extractNativeLibs\([^)]*\)=false", manifest)),
    }
    if badging_exit or manifest_exit or not all(checks.values()):
        errors.append("Manifest constraint check failed")
    report = {"scope": ("Release" if args.release else "Debug") + " APK static audit only; no device/runtime evidence", "apk": str(args.apk), "apkSha256": digest_file(args.apk), "apkBytes": args.apk.stat().st_size, "abi": args.abi, "nativeSha256": native_sha, "libraries": libraries, "signatureExit": signature_exit, "certificateSha256": certificates, "zipalign16kExit": align_exit, "manifestChecks": checks, "toolErrors": [v for v in (signature_error, align_error, badging_error, manifest_error) if v], "passed": not errors, "errors": errors}
    with args.output.open("x", encoding="utf-8") as target:
        json.dump(report, target, ensure_ascii=False, indent=2)
    print(json.dumps({"passed": report["passed"], "nativeLibraries": len(libraries), "errors": errors, "report": str(args.output)}, ensure_ascii=False))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
