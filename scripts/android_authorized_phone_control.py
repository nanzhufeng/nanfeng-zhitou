"""Ordinary input for an already user-authorized task. Never reads Android UI nodes.

This entry does not grant task authorization. The separate diagnostic entry stays
read-only. Input is limited to the original App/picker scopes and ordinary Back.
"""
import argparse,datetime,json,os,re,subprocess
from pathlib import Path
PHONE='3B157F009E800000'
ROOT=Path(__file__).resolve().parents[1]
SCOPES={'ibkr':{'com.nanzhufeng.zhitou.poc'},'fund':{'com.nanzhufeng.zhitou.poc','com.google.android.documentsui','com.android.documentsui'}}
def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--context',required=True,choices=SCOPES)
    parser.add_argument('--display-id',type=int,help='Explicit physical display ID from SurfaceFlinger for foldable screenshots')
    parser.add_argument('action',choices=('tap','swipe','keyevent','screenshot'))
    parser.add_argument('values',nargs='*',type=int)
    args=parser.parse_args(argv)
    v=args.values
    valid=(args.action=='tap' and len(v)==2 and all(0<=x<=10000 for x in v)) or (args.action=='swipe' and len(v)==5 and all(0<=x<=10000 for x in v[:4]) and 50<=v[4]<=2000) or (args.action=='keyevent' and v==[4]) or (args.action=='screenshot' and not v)
    if not valid:parser.error('仅支持有效坐标的tap/swipe、返回keyevent 4或screenshot；已拒绝其他操作。')
    sdk=os.environ.get('ANDROID_SDK_ROOT') or os.environ.get('ANDROID_HOME')
    if not sdk:raise RuntimeError('Android SDK未配置；拒绝猜测工具或设备。')
    adb=Path(sdk)/'platform-tools'/'adb.exe'
    if not adb.is_file():raise RuntimeError('ADB不存在；已停止。')
    def dev(*params):return subprocess.check_output([str(adb),'-s',PHONE,*params],timeout=30)
    def text(*params):return dev(*params).decode('utf-8',errors='replace').strip()
    if text('get-state')!='device' or text('shell','getprop','ro.serialno')!=PHONE:
        raise RuntimeError('指定主设备未就绪或身份不符；拒绝回落其他设备。')
    activities=text('shell','dumpsys','activity','activities')
    windows=text('shell','dumpsys','window')
    def package(raw,key):
        line=next((l for l in raw.splitlines() if key in l),'')
        m=re.search(r'\b([a-zA-Z][\w.]*)/[.\w$]+',line)
        return m.group(1) if m else None
    top=package(activities,'topResumedActivity=');focus=package(windows,'mCurrentFocus=')
    if top not in SCOPES[args.context] or focus!=top:
        raise RuntimeError('目标App／原文件选择器未同时获得前台与焦点；停止普通操作，不读取节点或绕过验证界面。')
    if args.action!='screenshot':dev('shell','input',args.action,*(str(x) for x in v))
    screenshot=dev('exec-out','screencap','-p',*(['-d',str(args.display_id)] if args.display_id is not None else []))
    if not screenshot.startswith(b'\x89PNG\r\n\x1a\n'):raise RuntimeError('未得到有效截图；停止，不回退节点树读取。')
    out=ROOT/'.runtime'/'phone-authorized-control'/datetime.datetime.now().strftime('%Y%m%d-%H%M%S-%f')
    out.mkdir(parents=True,exist_ok=True)
    (out/'screen-private.png').write_bytes(screenshot)
    print(json.dumps({'serial':PHONE,'scope':args.context,'foreground':top,'action':args.action,'screenshot':str(out/'screen-private.png'),'nodeTreeRead':False},ensure_ascii=False))
if __name__=='__main__':main()
