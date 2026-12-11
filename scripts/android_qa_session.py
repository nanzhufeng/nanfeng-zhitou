"""Run one macOS test command with a dedicated, automatically closed Android AVD."""
import argparse
import os
from pathlib import Path
import re
import signal
import socket
import subprocess
import sys
import time


def check_ports(port):
    for number in (port, port + 1):
        for address in ("127.0.0.1", "::1"):
            try:
                connection = socket.create_connection((address, number), timeout=1)
            except ConnectionRefusedError:
                continue
            with connection:
                raise RuntimeError(f"端口 {number} 已被占用，现有模拟器不归本次会话管理。")


def launch_emulator(binary, avd, port):
    return subprocess.Popen(
        [binary, "-avd", avd, "-port", str(port), "-read-only", "-no-window", "-no-audio",
         "-no-snapshot-load", "-no-snapshot-save"],
        stdin=subprocess.DEVNULL,
        start_new_session=True,
    )


def owns_console(process, port):
    if process.poll() is not None:
        return False
    try:
        probe = subprocess.run(
            ["/usr/sbin/lsof", "-nP", "-a", "-p", str(process.pid), f"-iTCP:{port}", "-sTCP:LISTEN"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=5,
        )
    except (OSError, subprocess.TimeoutExpired):
        return False
    return probe.returncode == 0


def adb_read(adb, serial, *command):
    try:
        result = subprocess.run(
            [adb, "-s", serial, *command], text=True, capture_output=True, timeout=5,
        )
    except subprocess.TimeoutExpired:
        return ""
    return result.stdout.strip() if result.returncode == 0 else ""


def console_matches(process, adb, serial, port, avd):
    if not owns_console(process, port):
        return False
    lines = adb_read(adb, serial, "emu", "avd", "name").splitlines()
    return bool(lines) and lines[0].strip() == avd and process.poll() is None


def wait_until_ready(process, adb, serial, port, avd, timeout, cancelled):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline and not cancelled():
        if process.poll() is not None:
            raise RuntimeError(f"模拟器在启动过程中退出，状态码 {process.returncode}。")
        if (
            console_matches(process, adb, serial, port, avd)
            and adb_read(adb, serial, "shell", "getprop", "ro.kernel.qemu") == "1"
            and adb_read(adb, serial, "shell", "getprop", "sys.boot_completed") == "1"
        ):
            return
        time.sleep(1)
    if not cancelled():
        raise RuntimeError(f"{serial} 启动超时。")


def run_test(command, serial, adb, emulator, cancelled):
    env = dict(os.environ, ANDROID_SERIAL=serial, NANFENG_QA_ADB=adb)
    process = subprocess.Popen(command, env=env, start_new_session=True)
    while not cancelled() and emulator.poll() is None:
        try:
            status = process.wait(timeout=1)
            return status if status >= 0 else 128 - status
        except subprocess.TimeoutExpired:
            continue
    if process.poll() is None:
        # This process group was created above for this one test command.
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        process.wait(timeout=10)
    if cancelled():
        return 130
    raise RuntimeError("模拟器在测试完成前退出，已中止测试。")


def close_emulator(process, adb, serial, port, avd):
    if process.poll() is not None:
        return
    if console_matches(process, adb, serial, port, avd):
        adb_read(adb, serial, "emu", "kill")
        try:
            process.wait(timeout=20)
            return
        except subprocess.TimeoutExpired:
            pass
    # The owned launcher may have failed before ADB came online.
    process.terminate()
    process.wait(timeout=15)


def run_session(args, adb, emulator, cancelled):
    serial = f"emulator-{args.port}"
    check_ports(args.port)
    if cancelled():
        return 130
    process = launch_emulator(emulator, args.avd, args.port)
    status = None
    try:
        wait_until_ready(process, adb, serial, args.port, args.avd, args.boot_timeout, cancelled)
        if cancelled():
            status = 130
        else:
            print(f"Android QA ready: {serial} ({args.avd})", flush=True)
            status = run_test(args.command, serial, adb, process, cancelled)
    finally:
        try:
            close_emulator(process, adb, serial, args.port, args.avd)
            print(f"Android QA closed: {serial} ({args.avd})", flush=True)
        except (OSError, subprocess.TimeoutExpired) as error:
            print(f"Android QA cleanup failed: {serial} PID {process.pid}: {error}", file=sys.stderr)
            if status == 0:
                status = 1
    return status


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--avd", required=True, help="已有的隔离 AVD 名称")
    parser.add_argument("--port", type=int, required=True, help="专用的本地偶数控制台端口")
    parser.add_argument("--boot-timeout", type=int, default=180)
    parser.add_argument("command", nargs=argparse.REMAINDER, help="-- 后的同步测试命令")
    args = parser.parse_args()
    if args.command[:1] != ["--"] or len(args.command) == 1:
        parser.error("请在 -- 后提供同步测试命令。")
    args.command.pop(0)
    if not re.fullmatch(r"[\w.-]+", args.avd) or not (5554 <= args.port <= 65534 and args.port % 2 == 0):
        parser.error("请提供隔离 AVD 名称和有效的偶数控制台端口。")
    if args.boot_timeout <= 0 or sys.platform != "darwin":
        parser.error("此入口适用于 macOS，启动超时必须大于零。")
    sdk = Path(os.environ.get("ANDROID_SDK_ROOT") or os.environ.get("ANDROID_HOME")
               or Path.home() / "Library/Android/sdk")
    adb = sdk / "platform-tools/adb"
    emulator = sdk / "emulator/emulator"
    if not (adb.is_file() and emulator.is_file()):
        parser.error("Android SDK 下的 adb 或 emulator 不存在。")
    stop_signal = None

    def cancel(signum, _frame):
        nonlocal stop_signal
        stop_signal = signum

    signal.signal(signal.SIGINT, cancel)
    signal.signal(signal.SIGTERM, cancel)
    try:
        status = run_session(args, str(adb), str(emulator), lambda: stop_signal is not None)
    except (RuntimeError, OSError, subprocess.TimeoutExpired) as error:
        print(f"Android QA: {error}", file=sys.stderr)
        return 128 + stop_signal if stop_signal else 1
    return 128 + stop_signal if stop_signal else status


if __name__ == "__main__":
    sys.exit(main())
