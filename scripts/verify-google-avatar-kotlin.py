"""Compile account/avatar adapters against cached actual Android APIs; host policy only."""
from pathlib import Path
import importlib.util,os,json,hashlib,sys
root=Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location('android_api',root/'scripts/verify-android-asset-access.py');api=importlib.util.module_from_spec(spec);spec.loader.exec_module(api)
if sys.platform == 'darwin':
    api.JAVA=Path('/Applications/Android Studio.app/Contents/jbr/Contents/Home/bin/java')
    api.SDK=Path.home()/'Library/Android/sdk/platforms/android-36/android.jar'
out=Path(os.environ.get('AVATAR_EVIDENCE',root/'.runtime/session-persistence'));out.mkdir(parents=True,exist_ok=True)
version='2.0.20' if (api.CACHE/'org.jetbrains.kotlin/kotlin-compiler-embeddable/2.0.20').is_dir() else '2.0.21'
compiler=[api.jar('org.jetbrains.kotlin',x,version) for x in ['kotlin-compiler-embeddable','kotlin-stdlib','kotlin-script-runtime','kotlin-daemon-embeddable']]+[api.jar('org.jetbrains.kotlin','kotlin-reflect','1.6.10'),api.jar('org.jetbrains.intellij.deps','trove4j','1.0.20200330'),api.jar('org.jetbrains','annotations','13.0')]
compiler.append(api.jar('org.jetbrains.kotlinx','kotlinx-coroutines-core-jvm','1.6.4'))
java=next((api.NATIVE/f'build/intermediates/javac/{flavor}/compile{flavor[0].upper()+flavor[1:]}JavaWithJavac/classes' for flavor in ['universalRelease','arm64Release'] if (api.NATIVE/f'build/intermediates/javac/{flavor}/compile{flavor[0].upper()+flavor[1:]}JavaWithJavac/classes'/api.PACKAGE/'BuildConfig.class').is_file()),api.NATIVE/'build/missing-release-classes')
assert (java/api.PACKAGE/'BuildConfig.class').is_file(),'Actual Release BuildConfig API classes required'
sources=[api.NATIVE/'src/main/java'/api.PACKAGE/(name+'.kt') for name in ['GoogleAvatarStore','NanfengCloudAuth','GoogleSessionPolicy','CloudSessionRenewal','CloudIdentityHttp']]+[api.NATIVE/'src/test/java'/api.PACKAGE/(name+'.kt') for name in ['GoogleAvatarContract','GoogleSessionContract','CloudSessionRecoveryContract','CloudIdentityHttpContract']]
classpath=[api.SDK,java,compiler[1],compiler[-1]];classes=out/'kotlin-classes'
api.run([api.JAVA,'-Xmx1024m','-cp',os.pathsep.join(map(str,compiler)),'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler','-no-stdlib','-no-reflect','-jvm-target','1.8','-classpath',os.pathsep.join(map(str,classpath)),'-d',classes,*sources])
result=api.run([api.JAVA,'-cp',os.pathsep.join(map(str,[classes,*classpath])),'com.nanzhufeng.zhitou.poc.GoogleAvatarContractKt'])
session_result=api.run([api.JAVA,'-cp',os.pathsep.join(map(str,[classes,*classpath])),'com.nanzhufeng.zhitou.poc.GoogleSessionContractKt'])
result+='; '+session_result
result+='; '+api.run([api.JAVA,'-cp',os.pathsep.join(map(str,[classes,*classpath])),'com.nanzhufeng.zhitou.poc.CloudSessionRecoveryContractKt'])
result+='; '+api.run([api.JAVA,'-cp',os.pathsep.join(map(str,[classes,*classpath])),'com.nanzhufeng.zhitou.poc.CloudIdentityHttpContractKt'])
receipt={'passed':True,'scope':'actual Android36 API compile plus host JVM URL policy; no device or live account','contract':result,'sources':{str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}}
(out/'kotlin-verification.json').write_text(json.dumps(receipt,indent=2),encoding='utf-8');print(result)
