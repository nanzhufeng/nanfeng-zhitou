#!/usr/bin/env python3
"""Offline Kotlin/API compile plus host JVM contracts; no Gradle, devices or APK."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / '.runtime' / 'asset-access-qa'
HOME = Path.home()
CACHE = HOME / '.gradle/caches/modules-2/files-2.1'
JAVA = Path('C:/Program Files/Android/Android Studio/jbr/bin/java.exe')
SDK = HOME / 'AppData/Local/Android/Sdk/platforms/android-36/android.jar'
NATIVE = ROOT / 'apps/desktop-mobile/src-tauri/gen/android/app'
PACKAGE = 'com/nanzhufeng/zhitou/poc'

def jar(group, module, version):
    paths = sorted((CACHE / group / module / version).glob('*/*.jar'))
    if len(paths) != 1:
        raise RuntimeError(f'Expected one cached jar: {group}:{module}:{version}')
    return paths[0]

def run(args):
    process = subprocess.run([str(x) for x in args], cwd=ROOT, capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=90)
    if process.returncode:
        print((process.stdout + process.stderr)[-12000:])
        raise RuntimeError(f'Compiler/contract failed with exit {process.returncode}')
    return process.stdout.strip()

def main():
    OUT.mkdir(parents=True, exist_ok=True)
    compiler_version = '2.0.20' if (CACHE / 'org.jetbrains.kotlin/kotlin-compiler-embeddable/2.0.20').is_dir() else '2.0.21'
    compiler = [jar('org.jetbrains.kotlin', x, compiler_version) for x in ['kotlin-compiler-embeddable', 'kotlin-stdlib', 'kotlin-script-runtime', 'kotlin-daemon-embeddable']]
    compiler += [jar('org.jetbrains.kotlin', 'kotlin-reflect', '1.6.10'), jar('org.jetbrains.intellij.deps', 'trove4j', '1.0.20200330'), jar('org.jetbrains', 'annotations', '13.0')]
    tauri = HOME / '.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-2.11.5/mobile/android/build/intermediates/compile_library_classes_jar/debug/bundleLibCompileToJarDebug/classes.jar'
    activity = NATIVE / 'build/tmp/kotlin-classes/x86_64Debug'
    if not SDK.is_file() or not tauri.is_file() or not (activity / PACKAGE / 'TauriActivity.class').is_file():
        raise RuntimeError('Missing Android 36 jar or existing real Tauri 2.11.5 API/classes; no stub fallback')
    java_classes = NATIVE / 'build/intermediates/javac/x86_64Debug/compileX86_64DebugJavaWithJavac/classes'
    classpath = [SDK, tauri, activity, java_classes, compiler[1], compiler[-1]]
    # Google login is compiled against the actual Credential Manager dependencies by Gradle.
    # Reuse those API classes here; this host lease contract does not exercise Google services.
    google_classes = NATIVE / 'build/tmp/kotlin-classes/arm64Debug'
    if not (google_classes / PACKAGE / 'GoogleAccountLogin.class').is_file():
        raise RuntimeError('Run :app:compileArm64DebugKotlin before this host API check; no Google stub fallback')
    classpath.append(google_classes)
    compiler.append(jar('org.jetbrains.kotlinx', 'kotlinx-coroutines-core-jvm', '1.6.4'))
    inventory = json.loads((ROOT / 'docs/ANDROID_DEPENDENCY_INVENTORY.json').read_text(encoding='utf-8'))
    dependencies = OUT / 'classpath'
    dependencies.mkdir(exist_ok=True)
    differences = [] if compiler_version == '2.0.20' else [{'module': 'host Kotlin compiler', 'required': '2.0.20', 'cached': compiler_version}]
    for item in inventory['artifacts']:
        if not item['group'].startswith('androidx.'):
            continue
        paths = sorted((CACHE / item['group'] / item['name'] / item['version']).glob('*/' + item['filename']))
        if len(paths) != 1:
            # Only this host API check may use the existing local API classpath.
            # Never change Gradle/lock files or claim the configured build passed.
            module = item['name']
            if not (CACHE / item['group'] / module).exists() and module.endswith('-android'):
                module = module.removesuffix('-android')
            versions = sorted((CACHE / item['group'] / module).glob('*'), key=lambda p: tuple(int(x) if x.isdigit() else 0 for x in p.name.split('.')))
            paths = sorted(versions[-1].glob('*/*')) if versions else []
            paths = [p for p in paths if p.suffix in ['.jar', '.aar']]
            differences.append({'module': f"{item['group']}:{item['name']}", 'required': item['version'], 'cached': versions[-1].name if paths else None})
            if not paths:
                continue
        source = paths[0]
        if source.suffix == '.jar':
            classpath.append(source)
        elif source.suffix == '.aar':
            target = dependencies / f"{item['group']}-{item['name']}-{item['version']}.jar"
            with zipfile.ZipFile(source) as archive:
                if 'classes.jar' in archive.namelist():
                    target.write_bytes(archive.read('classes.jar'))
                    classpath.append(target)
    sources = [NATIVE / 'src/main/java' / PACKAGE / f'{name}.kt' for name in ['AssetAccessSession', 'AssetAccessController', 'AssetAccessPlugin', 'NativeIdentitySession', 'IdentityTransportPlugin', 'MainActivity']]
    sources += [NATIVE / 'src/main/java' / PACKAGE / f'{name}.kt' for name in ['FinancialFileCandidate', 'FinancialFilePlugin', 'BackupFileExport', 'BackupExportJournal', 'BrokerPdfRenderer', 'BrokerPdfPng']]
    sources += [NATIVE / 'src/test/java' / PACKAGE / f'{name}.kt' for name in ['AssetAccessSessionContract', 'FinancialFileCandidateContract']]
    classes = OUT / 'classes'
    result = run([JAVA, '-Xmx1024m', '-cp', os.pathsep.join(map(str, compiler)), 'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler', '-no-stdlib', '-no-reflect', '-jvm-target', '1.8', f'-Xfriend-paths={google_classes}', '-classpath', os.pathsep.join(map(str, classpath)), '-d', classes, *sources])
    contract = run([JAVA, '-cp', os.pathsep.join(map(str, [classes, compiler[1]])), 'com.nanzhufeng.zhitou.poc.AssetAccessSessionContractKt'])
    receipt = {'ok': True, 'level': 'Android 36 API Kotlin compile with cached real Tauri 2.11.5 classes and local AndroidX API classpath; host JVM contracts only', 'contract': contract, 'sources': {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}, 'androidSdk': 36, 'requiredProjectSdk': 36, 'classpathVersionDifferences': differences, 'configuredAndroidBuildVerified': False, 'apkBuilt': False, 'deviceUsed': False}
    (OUT / 'receipt.json').write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(json.dumps({'ok': True, 'contract': contract, 'receipt': str(OUT / 'receipt.json')}, ensure_ascii=True))

if __name__ == '__main__':
    main()
