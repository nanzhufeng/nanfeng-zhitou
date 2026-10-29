"""Authorized ordinary input compatibility. All ADB calls mocked; no phone touched."""
import contextlib,io,pathlib,runpy,sys,unittest,tempfile
from unittest.mock import patch
ROOT=pathlib.Path(__file__).resolve().parents[1]
ENTRIES=[ROOT/'.runtime/fund-live-assets/phone-ui.py',ROOT/'.runtime/ibkr-read/phone-ui.py']
PHONE='3B157F009E800000'
class OrdinaryControlTest(unittest.TestCase):
    def call_entry(self,entry,argv,foreground='com.nanzhufeng.zhitou.poc',serial=PHONE,state='device',focus=None):
        calls=[]
        def output(a,**kw):
            calls.append(a[3:]);args=tuple(a[3:])
            if args[:3] == ('exec-out','screencap','-p'): return b'\x89PNG\r\n\x1a\nfixture'
            return {('get-state',):state.encode(),('shell','getprop','ro.serialno'):serial.encode(),('shell','dumpsys','activity','activities'):('topResumedActivity=ActivityRecord{0 u0 '+foreground+'/.MainActivity}').encode(),('shell','dumpsys','window'):('mCurrentFocus=Window{0 u0 '+(focus or foreground)+'/.MainActivity}').encode()}.get(args,b'')
        with patch.object(sys,'argv',[str(entry),*argv]),patch('subprocess.check_output',output),patch('pathlib.Path.mkdir'),patch('pathlib.Path.write_bytes'),contextlib.redirect_stdout(io.StringIO()),contextlib.redirect_stderr(io.StringIO()):
            try:runpy.run_path(str(entry),run_name='__main__')
            except (SystemExit,RuntimeError):pass
        return calls
    def test_legacy_tap_preserved_without_node_reads(self):
        for entry in ENTRIES:
            with self.subTest(entry=str(entry)):
                calls=self.call_entry(entry,['tap','101','202'])
                self.assertIn(['shell','input','tap','101','202'],calls)
                self.assertIn(['exec-out','screencap','-p'],calls)
                self.assertFalse(any('uiautomator' in c or 'instrument' in c for c in calls))
    def test_bad_context_or_device_never_inputs(self):
        for kwargs in ({'foreground':'com.android.systemui'},{'foreground':'unrelated.app'},{'focus':'com.android.systemui'},{'serial':'OTHER'},{'state':'offline'}):
            calls=self.call_entry(ENTRIES[0],['tap','10','20'],**kwargs)
            self.assertFalse(any('input' in c for c in calls))
    def test_unsafe_or_unrecognized_operations_reject_before_adb(self):
        for entry in ENTRIES:
            for args in (['uiautomator','dump'],['keyevent','26'],['tap','-1','20'],['swipe','1','2','3','4','99999']):
                with self.subTest(entry=str(entry),args=args):self.assertEqual([],self.call_entry(entry,args))
    def test_picker_scope_remains_specific_to_fund_entry(self):
        self.assertTrue(any('input' in c for c in self.call_entry(ENTRIES[0],['tap','10','20'],foreground='com.android.documentsui')))
        self.assertFalse(any('input' in c for c in self.call_entry(ENTRIES[1],['tap','10','20'],foreground='com.android.documentsui')))
    def test_swipe_and_back_compatibility(self):
        for args in (['swipe','10','20','30','40','350'],['keyevent','4']):
            calls=self.call_entry(ENTRIES[0],args)
            self.assertIn(['shell','input',*args],calls)
    def test_explicit_foldable_display_read(self):
        entry=ROOT/'scripts/android_authorized_phone_control.py'
        calls=self.call_entry(entry,['--context','ibkr','--display-id','4630946929504945811','screenshot'])
        self.assertIn(['exec-out','screencap','-p','-d','4630946929504945811'],calls)
        self.assertFalse(any('input' in c for c in calls))
if __name__=='__main__':unittest.main()
