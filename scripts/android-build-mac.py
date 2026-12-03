#!/usr/bin/env python3
"""Build Android on macOS without discovering, installing, or operating devices."""
import argparse
import json
import os
import re
import shlex
from pathlib import Path
import shutil
import subprocess
import sys
from urllib.parse import urlparse
from urllib.request import getproxies

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--target', choices=['aarch64', 'x86_64'], default='aarch64')
    parser.add_argument('--release', action='store_true', help='Use the existing formal signing identity; never install')
    args = parser.parse_args()
    if sys.platform != 'darwin':
        parser.error('This entry is for macOS; Windows keeps scripts/android-build.ps1')
    env = os.environ.copy()
    node = env.get('NANFENG_NODE') or shutil.which('node')
    if not node:
        parser.error('Set NANFENG_NODE to Node.js >=24.15 and <25')
    version = subprocess.check_output([node, '-p', 'process.versions.node'], text=True).strip()
    major, minor, _ = map(int, version.split('.'))
    if major != 24 or minor < 15:
        parser.error('Set NANFENG_NODE to Node.js >=24.15 and <25')
    sdk = Path(env.get('ANDROID_HOME') or env.get('ANDROID_SDK_ROOT') or Path.home() / 'Library/Android/sdk')
    ndks = sorted((sdk / 'ndk').glob('*'), key=lambda p: tuple(int(v) for v in p.name.split('.') if v.isdigit()))
    ndk = Path(env['NDK_HOME']) if env.get('NDK_HOME') else ndks[-1] if ndks else None
    java = Path(env.get('JAVA_HOME') or '/Applications/Android Studio.app/Contents/jbr/Contents/Home')
    if ndk is None:
        parser.error('An Android NDK is required; no toolchain will be installed implicitly')
    tools = ndk / 'toolchains/llvm/prebuilt/darwin-x86_64/bin'
    triple = args.target + '-linux-android'
    required = [java / 'bin/java', sdk / 'platforms/android-36/android.jar', tools / 'llvm-ar', tools / 'llvm-ranlib', tools / (triple + '24-clang')]
    for path in required:
        if not path.is_file():
            parser.error('Missing Android build prerequisite: ' + str(path))
    if triple not in subprocess.check_output(['rustup', 'target', 'list', '--installed'], text=True).splitlines():
        parser.error('Install the required Rust standard library with: rustup target add ' + triple)
    env.update(JAVA_HOME=str(java), ANDROID_HOME=str(sdk), ANDROID_SDK_ROOT=str(sdk), NDK_HOME=str(ndk))
    env['PATH'] = os.pathsep.join([str(Path(node).parent), str(java / 'bin'), str(tools), env.get('PATH', '')])
    env.setdefault('CARGO_TARGET_DIR', str(Path.home() / 'Library/Caches/nanfeng-zhitou/target'))
    env.setdefault('CARGO_BUILD_JOBS', '2')
    # Gradle's JVM does not otherwise inherit the Mac's configured HTTP proxy.
    # Keep this invocation local; never alter network settings or TLS verification.
    proxy = getproxies().get('https') or getproxies().get('http')
    if not proxy:
        settings = subprocess.run(['scutil', '--proxy'], capture_output=True, text=True, check=True).stdout
        values = dict(re.findall(r'^\s*(HTTPS?Enable|HTTPS?Proxy|HTTPS?Port)\s*:\s*(\S+)\s*$', settings, re.MULTILINE))
        for protocol in ('HTTPS', 'HTTP'):
            if values.get(protocol + 'Enable') == '1' and values.get(protocol + 'Proxy') and values.get(protocol + 'Port', '').isdigit():
                proxy = 'http://' + values[protocol + 'Proxy'] + ':' + values[protocol + 'Port']
                break
    if proxy:
        endpoint = urlparse(proxy if '://' in proxy else 'http://' + proxy)
        if endpoint.scheme in ('http', 'https') and endpoint.hostname and not endpoint.username and not endpoint.password:
            port = endpoint.port or (443 if endpoint.scheme == 'https' else 80)
            options = [value for protocol in ('http', 'https') for value in (f'-D{protocol}.proxyHost={endpoint.hostname}', f'-D{protocol}.proxyPort={port}')]
            options.append('-Dhttp.nonProxyHosts=localhost|127.*|[::1]')
            # Gradle forwards launcher command-line properties to an existing daemon.
            # gradlew evaluates GRADLE_OPTS as shell words; quote the non-proxy list.
            env['GRADLE_OPTS'] = ' '.join(filter(None, [env.get('GRADLE_OPTS', ''), *(shlex.quote(option) for option in options)]))
    # OpenSSL's install_dev otherwise looks for an obsolete GNU ranlib name.
    for name, value in [('CC', tools / (triple + '24-clang')), ('AR', tools / 'llvm-ar'), ('RANLIB', tools / 'llvm-ranlib')]:
        env[name + '_' + triple] = str(value)
        env[name + '_' + triple.replace('-', '_')] = str(value)
    flags = ['-C', 'link-arg=-Wl,-z,max-page-size=16384']
    env['CARGO_ENCODED_RUSTFLAGS'] = '\x1f'.join(filter(None, [env.get('CARGO_ENCODED_RUSTFLAGS', ''), '\x1f'.join(flags)]))
    manager = json.loads((ROOT / 'package.json').read_text())['packageManager']
    command = ['npm', 'exec', '--yes', '--package=' + manager, '--', 'pnpm', '--filter', '@nanfeng/desktop-mobile', 'exec', 'tauri', 'android', 'build', '--target', args.target, '--apk', '--ci']
    if not args.release:
        command.append('--debug')
    print(f'Android build only: {args.target}, {"formal release" if args.release else "isolated emulator debug"}; Node {version}; {manager}', flush=True)
    return subprocess.call(command, cwd=ROOT, env=env)


if __name__ == '__main__':
    raise SystemExit(main())
