"""Compile native viewport geometry; normal App compilation validates MainActivity."""
from pathlib import Path
import runpy,subprocess,os,json,hashlib,datetime

ROOT=Path(__file__).resolve().parents[1]
base=runpy.run_path(str(ROOT/'scripts/verify-android-asset-access.py'))
jar=base['jar'];java=base['JAVA'];cache=base['CACHE'];native=base['NATIVE']
out=ROOT/'.runtime/android-viewport-insets-qa';out.mkdir(exist_ok=True)
version='2.0.20' if (cache/'org.jetbrains.kotlin/kotlin-compiler-embeddable/2.0.20').is_dir() else '2.0.21'
compiler=[jar('org.jetbrains.kotlin',n,version) for n in ['kotlin-compiler-embeddable','kotlin-stdlib','kotlin-script-runtime','kotlin-daemon-embeddable']]
compiler += [jar('org.jetbrains.kotlin','kotlin-reflect','1.6.10'),jar('org.jetbrains.intellij.deps','trove4j','1.0.20200330'),jar('org.jetbrains','annotations','13.0'),jar('org.jetbrains.kotlinx','kotlinx-coroutines-core-jvm','1.6.4')]
package='com/nanzhufeng/zhitou/poc'
sources=[native/'src/main/java'/package/'MainActivity.kt',native/'src/main/java'/package/'WebViewViewportInsets.kt',ROOT/'tests/android/WebViewViewportInsetsContract.kt']
tauri=Path.home()/'.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-2.11.5/mobile/android/build/intermediates/compile_library_classes_jar/debug/bundleLibCompileToJarDebug/classes.jar'
deps=sorted((ROOT/'.runtime/asset-access-qa/classpath').glob('*.jar'));assert deps and tauri.is_file()
classpath=[base['SDK'],tauri,native/'build/tmp/kotlin-classes/x86_64Debug',native/'build/intermediates/javac/x86_64Debug/compileX86_64DebugJavaWithJavac/classes',compiler[1],compiler[-2],*deps]
classes=out/'classes';classes.mkdir(exist_ok=True)
def run(args):
 r=subprocess.run([str(x) for x in args],cwd=ROOT,capture_output=True,encoding='utf-8',errors='replace',timeout=60,creationflags=subprocess.CREATE_NO_WINDOW)
 if r.returncode:print((r.stdout+r.stderr)[-6000:]);raise SystemExit(r.returncode)
 return r.stdout.strip()
before={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}
run([java,'-Xmx1024m','-cp',os.pathsep.join(map(str,compiler)),'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler','-no-stdlib','-no-reflect','-jvm-target','1.8','-classpath',os.pathsep.join(map(str,[compiler[1],compiler[-2]])),'-d',classes,*sources[1:]])
result=run([java,'-Xmx512m','-cp',os.pathsep.join(map(str,[classes,compiler[1]])),'com.nanzhufeng.zhitou.poc.WebViewViewportInsetsContractKt'])
assert before=={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}
receipt={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'ok':True,'actualMainActivityCompiled':False,'actualViewportHelperCompiled':True,'androidApiStubsUsed':False,'deviceTestsRun':False,'contracts':result,'sources':before,'scope':'pure JVM geometry; MainActivity requires normal App compilation'}
(out/'receipt.json').write_text(json.dumps(receipt,indent=2),encoding='utf-8');print(json.dumps(receipt))
