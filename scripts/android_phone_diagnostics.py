"""Fixed read-only phone diagnostics; UI automation requires an explicit verified AVD.

No arbitrary shell passthrough, permission/shortcut writes, install or instrumentation.
"""
import argparse
import datetime
import json
import os
from pathlib import Path
import re
import subprocess

PHONE = '3B157F009E800000'
ROOT = Path(__file__).resolve().parents[1]

def adb_path():
    sdk = os.environ.get('ANDROID_SDK_ROOT') or os.environ.get('ANDROID_HOME')
    if not sdk:
        raise RuntimeError('未配置 Android SDK；拒绝猜测设备或工具路径。')
    path = Path(sdk)/'platform-tools'/'adb.exe'
    if not path.is_file():
        raise RuntimeError('ADB 不存在；已停止。')
    return str(path)

def read(adb, serial, *args):
    phone_reads = {
        ('get-state',), ('shell','getprop','ro.serialno'),
        ('exec-out','screencap','-p'), ('shell','dumpsys','window','windows'),
        ('shell','content','query','--uri','content://com.nanzhufeng.expensecapture.audit/capture-service/recent'),
    }
    if serial == PHONE:
        if args not in phone_reads:
            raise RuntimeError('主设备命令不在只读取证白名单；已在执行前拒绝。')
    elif not re.fullmatch(r'emulator-\d+',serial or ''):
        raise RuntimeError('目标身份未知；已在执行前拒绝。')
    return subprocess.check_output([adb,'-s',serial,*args],timeout=30)

def require_isolated_emulator(adb, serial, expected_avd):
    if not re.fullmatch(r'emulator-\d+', serial or '') or not expected_avd:
        raise RuntimeError('自动化仅允许显式指定的隔离模拟器序列号和 AVD 名称；主设备已拒绝。')
    if read(adb,serial,'get-state').decode().strip() != 'device':
        raise RuntimeError('模拟器未就绪；已停止。')
    if read(adb,serial,'shell','getprop','ro.kernel.qemu').decode().strip() != '1':
        raise RuntimeError('目标未证实为模拟器；已停止。')
    name=read(adb,serial,'emu','avd','name').decode().splitlines()[0].strip()
    if name != expected_avd:
        raise RuntimeError('实际 AVD 与本任务指定目标不一致；已停止。')

def phone_snapshot(adb, out):
    # Only these fixed read operations reach the main phone.
    if read(adb,PHONE,'get-state').decode().strip() != 'device':
        raise RuntimeError('指定主设备未连接；拒绝回落其他设备。')
    if read(adb,PHONE,'shell','getprop','ro.serialno').decode().strip() != PHONE:
        raise RuntimeError('主设备身份不一致；已停止。')
    out.mkdir(parents=True,exist_ok=True)
    for filename,args in [
        ('screen-private.png',('exec-out','screencap','-p')),
        ('focus-private.txt',('shell','dumpsys','window','windows')),
        ('capture-service.txt',('shell','content','query','--uri','content://com.nanzhufeng.expensecapture.audit/capture-service/recent')),
    ]:
        (out/filename).write_bytes(read(adb,PHONE,*args))
    print(json.dumps({'mode':'read-only','serial':PHONE,'evidence':str(out)},ensure_ascii=False))

def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--serial',default=PHONE)
    parser.add_argument('--avd')
    parser.add_argument('--hierarchy',action='store_true')
    parser.add_argument('--tap',nargs=2,type=int)
    args=parser.parse_args(argv)
    # Reject before resolving ADB or running any command.
    automated=args.hierarchy or args.tap is not None
    if automated and (args.serial==PHONE or not re.fullmatch(r'emulator-\d+',args.serial) or not args.avd):
        parser.error('主设备仅允许只读取证；自动化须显式指定隔离模拟器 --serial emulator-N --avd NAME。')
    if not automated and (args.serial!=PHONE or args.avd):
        parser.error('未识别的取证目标；已停止。')
    adb=adb_path()
    if not automated:
        stamp=datetime.datetime.now().strftime('%Y%m%d-%H%M%S-%f')
        phone_snapshot(adb,ROOT/'.runtime'/'phone-readonly'/stamp)
        return
    require_isolated_emulator(adb,args.serial,args.avd)
    if args.tap is not None:
        read(adb,args.serial,'shell','input','tap',*(str(x) for x in args.tap))
    if args.hierarchy:
        # /dev/tty avoids persistent device files. This is unreachable for physical devices.
        result=read(adb,args.serial,'shell','uiautomator','dump','/dev/tty')
        print(result.decode('utf-8',errors='replace'))

if __name__=='__main__': main()
