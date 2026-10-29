"""Diagnostic and unsafe legacy routes stay read-only. No real ADB executed."""
import pathlib
import runpy
import subprocess
import sys
import unittest
import tempfile
from unittest.mock import patch

ROOT = pathlib.Path(__file__).resolve().parents[1]
ENTRIES = [ROOT/'.runtime/fund-live-assets/phone-ui.py', ROOT/'.runtime/ibkr-read/phone-ui.py']

class PhoneEntrySafetyTest(unittest.TestCase):
    def test_low_level_phone_transport_rejects_any_unlisted_command(self):
        ns=runpy.run_path(str(ROOT/'scripts/android_phone_diagnostics.py'))
        for serial,args in [(ns['PHONE'],('shell','uiautomator','dump','/dev/tty')),(ns['PHONE'],('shell','input','tap','1','2')),('UNKNOWN',('get-state',))]:
            with self.subTest(serial=serial,args=args),patch('subprocess.check_output') as call:
                with self.assertRaises(RuntimeError):ns['read']('adb',serial,*args)
                call.assert_not_called()
    def test_legacy_unsafe_arguments_are_rejected_before_adb(self):
        for entry in ENTRIES:
            calls=[]
            def output(args, **kwargs):
                calls.append(args)
                return 'topResumedActivity=com.nanzhufeng.zhitou.poc/.MainActivity' if kwargs.get('text') else b'<hierarchy/>'
            def run(args, **kwargs):
                calls.append(args)
                return subprocess.CompletedProcess(args,0,b'',b'')
            with self.subTest(entry=str(entry)), patch.object(sys,'argv',[str(entry),'uiautomator','dump']), patch('subprocess.check_output',output), patch('subprocess.run',run):
                try: runpy.run_path(str(entry),run_name='__main__')
                except SystemExit: pass
                self.assertEqual([],calls,'Legacy input must stop before any device command')

    def test_physical_or_ambiguous_automation_is_rejected_before_adb(self):
        for argv in (['--hierarchy'],['--tap','1','2'],['--serial','emulator-5592','--hierarchy'],['--serial','UNKNOWN','--avd','qa','--hierarchy']):
            with self.subTest(argv=argv), patch.object(sys,'argv',['tool',*argv]), patch('subprocess.check_output') as call:
                with self.assertRaises(SystemExit):runpy.run_path(str(ROOT/'scripts/android_phone_diagnostics.py'),run_name='__main__')
                call.assert_not_called()

    def test_avd_identity_mismatch_never_runs_automation(self):
        ns=runpy.run_path(str(ROOT/'scripts/android_phone_diagnostics.py'))
        for responses in ([b'offline'],[b'device',b'0'],[b'device',b'1',b'OtherTask\nOK']):
            with self.subTest(responses=responses), patch('subprocess.check_output',side_effect=responses) as call:
                with self.assertRaises(RuntimeError):ns['require_isolated_emulator']('adb','emulator-5592','TaskOwned')
                self.assertFalse(any('uiautomator' in c.args[0] or 'input' in c.args[0] for c in call.call_args_list))

    def test_readonly_snapshot_uses_only_fixed_observation_commands(self):
        ns=runpy.run_path(str(ROOT/'scripts/android_phone_diagnostics.py'))
        calls=[]
        def read(adb,serial,*args):
            self.assertEqual(ns['PHONE'],serial)
            calls.append(args)
            return {('get-state',):b'device',('shell','getprop','ro.serialno'):ns['PHONE'].encode()}.get(args,b'evidence')
        # Patch the actual function global namespace used by the public snapshot.
        fn=ns['phone_snapshot'];old=fn.__globals__['read'];fn.__globals__['read']=read
        try:
            with tempfile.TemporaryDirectory() as tmp:fn('adb',pathlib.Path(tmp))
        finally:fn.__globals__['read']=old
        self.assertEqual([('get-state',),('shell','getprop','ro.serialno'),('exec-out','screencap','-p'),('shell','dumpsys','window','windows'),('shell','content','query','--uri','content://com.nanzhufeng.expensecapture.audit/capture-service/recent')],calls)

    def test_verified_avd_allows_hierarchy_after_identity_checks(self):
        ns=runpy.run_path(str(ROOT/'scripts/android_phone_diagnostics.py'))
        with patch('subprocess.check_output',side_effect=[b'device',b'1',b'TaskOwned\nOK']) as call:
            ns['require_isolated_emulator']('adb','emulator-5592','TaskOwned')
            self.assertEqual(3,call.call_count)

if __name__=='__main__': unittest.main()
