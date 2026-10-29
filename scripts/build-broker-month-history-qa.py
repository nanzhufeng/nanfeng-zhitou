"""Exact historical mapping + current history/UI proof; original x86 Job build."""
from pathlib import Path
import hashlib,json,sys,tomllib
sys.dont_write_bytecode=True
ROOT=Path(__file__).resolve().parent.parent
QA=ROOT/'.runtime/android-identity-qa'
TAG='history-race-job-app-01a12f86-x86-64'
CURRENT_M0='--m0-public-identity' in sys.argv[1:]
M0=QA/'m0-public-identity-banner-ui-binding-01a12fb6.json'
CURRENT_VIEWPORT='--m0-native-viewport' in sys.argv[1:]
VIEWPORT=QA/'m0-native-viewport-ui-binding-01a1304d.json'
CURRENT_BACK='--m0-native-back' in sys.argv[1:]
BACK=QA/'m0-native-back-ui-binding-01a130a2.json'
assert sum([CURRENT_M0,CURRENT_VIEWPORT,CURRENT_BACK])<=1,'select one explicit M0 proof'
if CURRENT_M0:
 TAG='m0-public-identity-job-app-01a1300f-x86-64'
 sys.argv.remove('--m0-public-identity')
if CURRENT_VIEWPORT:
 TAG='m0-native-viewport-job-app-01a130a2-x86-64'
 sys.argv.remove('--m0-native-viewport')
if CURRENT_BACK:
 TAG='m0-native-back-job-app-01a130a2-x86-64'
 sys.argv.remove('--m0-native-back')
if '--proved-natural-exit' in sys.argv[1:]:
 TAG='history-natural-exit-job-app-01a12f86-x86-64'
 sys.argv.remove('--proved-natural-exit')
OLD=QA/'m3-job-x86-app-build-01a12dc6.py'
RETAINED=QA/'m3-ui-current-x86-build-01a12e64.py'
HISTORY=QA/'m3-bounded-history-final-binding-01a12f03.json'
UI=QA/'m3-history-race-final-complete-ui-01a12f86-binding.json'
EXIT_PROOF=QA/'m3-history-job-natural-exit-complete-proof-01a12f86.json'
CHANGED={
 'crates/storage/src/broker_months.rs':('487ff1af5e5a57353ada78a0df7b1bfc18bb2363eff4169947118c3a29f82130','281dbe5abcd650d7a80a407ebd2e10b9d5ec3caf2d7003ec7da29f54dbf9e0df'),
 'apps/desktop-mobile/src-tauri/src/broker_flex_http.rs':('51a1e282b1dd68d9d1bafb546ee9f1aeff51e020e22b521ed433223fb6711716','7786d41d12a68666f84d0947cc9f9f637fee393dbf0be79e2309f6aeee0667ef')}

def sha(path):
 with Path(path).open('rb') as stream:return hashlib.file_digest(stream,'sha256').hexdigest()
def load(path):return json.loads(Path(path).read_text(encoding='utf-8-sig'))
def replace_once(text,old,new):
 assert text.count(old)==1,old
 return text.replace(old,new,1)

def current_monitors(records):
 proof=load(EXIT_PROOF)
 assert sha(EXIT_PROOF)=='5bd4fe8769e467ccb297609753f744e2fd7631e1535d5ad80dbc27ea592f7ac9'
 for p,h in records.items():
  actual=sha(ROOT/p)
  if actual!=h:
   change=proof['monitorChanges'][str((ROOT/p).resolve())]
   assert change=={'prior':h,'current':actual}

def current_m0_ui():
 assert sha(M0)=='be8f8da0caafcebff327d589687db702ca45a6ac44cfa8d62726a2ae63d7b0bd'
 proof=load(BACK if CURRENT_BACK else VIEWPORT if CURRENT_VIEWPORT else M0)
 if CURRENT_BACK:
  assert sha(BACK)=='eb69ca715c2719530537c10786dbd15124525c6aecd37f3497c458e4f4b21d56'
  assert sha(VIEWPORT)==proof['inheritedViewportBindingSha256']=='3634ac795f584b0647c4750d8bca8f1b935148730752866ca03aee5cc08d25aa'
  viewport=load(VIEWPORT);geometry=viewport['geometry']
  assert sha(ROOT/geometry['receipt'])==geometry['sha256'] and sha(ROOT/geometry['log'])==geometry['logSha256']
  assert geometry['contracts']==6 and geometry['skipped']==0
  helper='apps/desktop-mobile/src-tauri/gen/android/app/src/main/java/com/nanzhufeng/zhitou/poc/WebViewViewportInsets.kt'
  assert sha(ROOT/helper)==viewport['nativeSourceSha256'][helper]==proof['nativeSources'][helper]
  assert set(proof['additionalUiSources'])=={'apps/desktop-mobile/src/PersonalMenu.tsx','apps/desktop-mobile/src/AssetOverview.tsx','apps/desktop-mobile/src/mobileBack.ts','apps/desktop-mobile/src/MobileBack.interaction.mjs'}
  assert len(proof['nativeSources'])==3
  for group in ['additionalUiSources','nativeSources']:
   for p,h in proof[group].items():assert sha(ROOT/p)==h
  assert sha(ROOT/proof['nativeBackRedReceipt'])==proof['nativeBackRedReceiptSha256']
  assert not proof['actualBackNativeApiCompiled'] and not proof['currentAndroidApkHasBackFix'] and not proof['nativeCrashCauseResolved']
  old=load(M0)
  assert {p for p,h in old['sourceSha256'].items() if proof['sourceSha256'][p]!=h}=={'apps/desktop-mobile/src/InvestmentWorkspace.tsx','apps/desktop-mobile/src/featureReviewCatalog.ts'}
 if CURRENT_VIEWPORT:
  assert sha(VIEWPORT)=='3634ac795f584b0647c4750d8bca8f1b935148730752866ca03aee5cc08d25aa'
  geometry=proof['geometry'];receipt=load(ROOT/geometry['receipt'])
  assert sha(ROOT/geometry['receipt'])==geometry['sha256']
  assert sha(ROOT/geometry['log'])==geometry['logSha256']
  assert geometry['contracts']==6 and geometry['skipped']==0 and not geometry['actualMainActivityCompiled']
  assert receipt['ok'] and receipt['actualViewportHelperCompiled'] and not receipt['actualMainActivityCompiled']
  assert not receipt['androidApiStubsUsed'] and not receipt['deviceTestsRun']
  assert receipt['contracts']=='WebView viewport contracts: 6 passed, 0 skipped'
  for p,h in receipt['sources'].items():assert sha(ROOT/p)==h
  assert len(proof['nativeSourceSha256'])==2 and len(proof['necessaryDeclaredTestSources'])==3
  for group in ['nativeSourceSha256','necessaryDeclaredTestSources']:
   for p,h in proof[group].items():assert sha(ROOT/p)==h
  old=load(M0)
  assert {p for p,h in old['sourceSha256'].items() if proof['sourceSha256'].get(p)!=h}=={'apps/desktop-mobile/src/featureReviewCatalog.ts'}
  assert proof['sourceSha256']['apps/desktop-mobile/src/featureReviewCatalog.ts']=='267430447eb1bd931ce370fb8e7683eaf5d10418cb494d8c178cbf592d26e7b1'
  assert not proof['currentAndroidApkHasFix'] and not proof['fullMasterComplete']
 expected={'apps/desktop-mobile/src/Identity.tsx','apps/desktop-mobile/src/InvestmentWorkspace.tsx','apps/desktop-mobile/src/featureReviewCatalog.ts','apps/desktop-mobile/src/IdentityGuest.interaction.mjs'}
 assert set(proof['sourceSha256'])==expected
 for p,h in proof['sourceSha256'].items():assert sha(ROOT/p)==h
 assert proof['neededDifferentCases']==(3 if CURRENT_BACK else 5) and proof['skip']==0 and proof['typescriptExit']==0
 assert proof['typescriptLogBytes']==0 and not proof['originalFinancial56Rerun'] and not proof['nativeFinanceChanged']
 assert sha(ROOT/proof['neededLog'])==proof['neededLogSha256']
 log=(ROOT/proof['neededLog']).read_text(encoding='utf-8')
 count=3 if CURRENT_BACK else 5
 assert f'\u2139 tests {count}' in log and f'\u2139 pass {count}' in log and '\u2139 fail 0' in log and '\u2139 skipped 0' in log
 return proof

def binding(root,qa):
 assert sha(OLD)=='3af76bb227a1c1c08b762c0d31a6f0ffebc4d5e2f683af6fb39b199978e91596'
 assert sha(RETAINED)=='72d5f82bbc3704a5b8c46e9fef9f2f6b305204de204436440c56a6efcbfb8887'
 assert sha(HISTORY)=='fdff26987785dd994a6cae11569f9d007bd5b1f9575a1bd0e6055d8772f1f27e'
 assert sha(UI)=='437758e44456485d2df74d223da4df94170bdb91945e6b8d34e82ca78420cc8e'
 current=load(HISTORY);native=load(current['nativeGuard']['path'])
 proof=load(EXIT_PROOF)
 assert proof['purePassed']==47 and proof['pureSkipped']==0 and not proof['oldActualPartialReclassified']
 assert sha(proof['greenLog'])==proof['greenLogSha256']
 assert len(proof['monitorChanges'])==2
 assert {Path(p).name for p in proof['monitorChanges']}=={'monitor_process_ownership.py','monitor_app_build_runtime.py'}
 for p,change in proof['monitorChanges'].items():assert sha(p)==change['current']
 for p,h in proof['tests'].items():assert sha(root/p)==h
 for p,h in proof['redLogs'].items():assert sha(p)==h
 assert native['complete'] and native['exitCode']==0 and native['sourceStable'] and native['monitorDependenciesStable'] and not native['ownershipUncertain']
 assert native['stopReason'] is None and not native['cleanupErrors'] and not native['ownResidualPids']
 for key in ['nativeGuard','nativeExe','nativeDto','contractTargetMetadata']:
  item=current[key];assert sha(root/item['path'])==item['sha256']
 assert len(current['nativeSourceHashes'])==26
 for p,h in current['nativeSourceHashes'].items():assert sha(root/p)==h
 current_monitors(current['monitorHashes'])
 dep=current['actualNativeDepfile'];assert sha(dep['path'])==dep['sha256'] and dep['count']==349
 assert len(dep['observedAfterBuildInputs'])==349
 for p,h in dep['observedAfterBuildInputs'].items():assert sha(p)==h
 historical=load(qa/'m3-mixed-trade-fixture-final-native-01a12b5f.json')
 for p,(old,new) in CHANGED.items():
  assert historical['sourceHashes'][p]==old and current['nativeSourceHashes'][p]==new and sha(root/p)==new
 # Preserve the original archive/exe/DTO, QA-entry byte diff, monitor and target
 # assertions. Replace only the exact dated source-currentness claims, binding
 # these two production changes to the current Native closure above.
 text=RETAINED.read_text(encoding='utf-8');boundary=" up=qa/'m3-month-failure-reference-final-binding-01a12e64.json';ui=load(up)"
 assert text.count(boundary)==1;prefix=text[:text.index(boundary)]
 prefix=replace_once(prefix,'assert diff=={entry,manifest},diff','assert diff=={entry,manifest,*changed},diff')
 prefix=replace_once(prefix,'assert len(unchanged)==21','assert len(unchanged)==19')
 block='[[bin]]\nname = "mobile-broker-history-contract"\npath = "../../apps/desktop-mobile/src-tauri/src/bin/mobile-broker-history-contract.rs"\nrequired-features = ["foundation-probe"]\n\n'
 prefix=replace_once(prefix,' stripped=(root/manifest).read_bytes()',f' blocks.append({block.encode()!r})\n stripped=(root/manifest).read_bytes()')
 prefix=replace_once(prefix,'=={manifest}\n assert all(sha(root/p)==h for p,h in nav', '=={manifest,*changed}\n assert all(sha(root/p)==h for p,h in nav')
 prefix=replace_once(prefix," assert all(sha(root/p)==h for p,h in generic['native']['sourceHashes'].items())", " assert {p for p,h in generic['native']['sourceHashes'].items() if sha(root/p)!=h}=={manifest,*changed}")
 prefix=replace_once(prefix," assert all(sha(root/p)==h for p,h in nav['monitorHashes'].items())"," current_monitors(nav['monitorHashes'])")
 prefix=replace_once(prefix," assert all(sha(root/p)==h for p,h in generic['native']['monitorHashes'].items())"," current_monitors(generic['native']['monitorHashes'])")
 result=" return {'historicalNativeReceiptSha256':sha(historical),'immutableBindingSha256':sha(established_path),'retainedHistoricalExeSha256':sha(retained),'retainedHistoricalEntrySha256':sha(oldentry),'historicalDtoSha256':sha(dto),'historicalNativeInputCount':23,'unchangedCurrentInputs':unchanged,'exactHistoricalDiff':sorted(diff),'currentQaEntrySha256':sha(root/entry),'currentManifestSha256':sha(root/manifest),'changedHistoricalMonitors':monitor_diff,'navEvidenceSha256':sha(navpath),'navExeSha256':nav['exeSha'],'navDtoSha256':nav['dtoSha'],'genericEvidenceSha256':sha(gp),'genericExeSha256':generic['native']['exeSha256'],'genericDtoSha256':generic['native']['dtoSha256'],'historicalNativeReexecuted':False,'allHistoricalCasesClaimedCurrent':False}\n"
 ns={'__file__':str(RETAINED),'__name__':'explicit_historical_mapping','changed':CHANGED,'current_monitors':current_monitors}
 exec(compile(prefix+result,str(RETAINED)+':exact-history-adaptation','exec'),ns)
 history=ns['binding'](root,qa)
 ui=load(UI);assert ui['pass'] and ui['directDeclaredInputsStable'] and ui['before']==ui['after']
 assert ui['counts']=={'tests':56,'pass':56,'fail':0,'skipped':0} and ui['testExit']==ui['typescriptExit']==0
 m0=current_m0_ui() if CURRENT_M0 or CURRENT_VIEWPORT or CURRENT_BACK else None
 differences={p:{'historical':h,'current':sha(p)} for p,h in ui['after'].items() if sha(p)!=h}
 if m0:
  catalog=str((root/'apps/desktop-mobile/src/featureReviewCatalog.ts').resolve())
  expected_diff={catalog:{'historical':'26a22d63423596d1b7dc750f745dc8fddb574263e600015672bd5c08858dbf9b','current':m0['sourceSha256']['apps/desktop-mobile/src/featureReviewCatalog.ts']}}
  assert differences==expected_diff
 else:assert not differences
 assert sha(ui['log'])==ui['logSha256'] and sha(ui['typescriptLog'])==ui['typescriptLogSha256']
 assert ui['currentNativeDto']['sha256']==current['nativeDto']['sha256']
 for row in ui['reusedHistoricalDtosNotNewNativeRuns']:assert sha(root/row['path'])==row['sha256']
 metadata=qa/'m3-history-race-app-metadata-01a12f86.json';meta=load(metadata)
 assert meta['target_directory'].replace('\\','/')=='D:/CodexBuildCache/nanfeng-zhitou-target'
 app=next(p for p in meta['packages'] if p['name']=='nanfeng-zhitou')
 target=next(t for t in app['targets'] if t['name']=='nanfeng-zhitou-app')
 assert target['kind']==['bin'] and target.get('required-features',[])==[] and Path(target['src_path']).is_file()
 for manifest in ['crates/runtime-contracts/Cargo.toml','apps/desktop-mobile/src-tauri/Cargo.toml']:
  target=next(t for t in tomllib.loads((root/manifest).read_text(encoding='utf-8'))['bin'] if t['name']=='mobile-broker-history-contract')
  assert target['required-features']==['foundation-probe']
 runtime=next(p for p in meta['packages'] if p['name']=='nanfeng-runtime-contracts')
 assert all(Path(t['src_path']).is_file() for t in runtime['targets'])
 api=root/'apps/desktop-mobile/src-tauri/src/android_broker_month.rs';lib=root/'apps/desktop-mobile/src-tauri/src/lib.rs'
 code=api.read_text(encoding='utf-8');registered=lib.read_text(encoding='utf-8')
 branch='if let Command::History{cursor,source}=command{return local_ai(app,state.inner().clone(),move|runtime,_,_|runtime.broker_month_history(&key,&access_id,&cursor,&source).map_err(failure)).await.map(|view|Reply{view,status:"read".into()});}'
 assert code.count(branch)==1 and code.index(branch)<code.index('let (request,source,confirmed,cancel,resume)=')
 assert registered.count('android_identity::broker_month::identity_broker_month')==2
 viewport={'currentViewportBindingSha256':sha(VIEWPORT),'currentViewportNativeSources':m0['nativeSourceSha256'],'currentViewportGeometry':m0['geometry'],'currentViewportNecessaryTestSources':m0['necessaryDeclaredTestSources'],'viewportProofScope':'six pure geometry contracts and five necessary UI cases; actual MainActivity compilation requires this normal App build','reusedPublicIdentityBindingSha256':sha(M0)} if CURRENT_VIEWPORT else {}
 if CURRENT_BACK:viewport={'currentBackBindingSha256':sha(BACK),'currentBackNativeSources':m0['nativeSources'],'currentBackUiSources':m0['additionalUiSources'],'inheritedViewportBindingSha256':sha(VIEWPORT),'currentBackScope':m0['scope'],'oldPhysicalBackFailureRetained':True,'nativeCrashCauseResolved':False}
 return {**history,**viewport,'currentHistoryBindingSha256':sha(HISTORY),'currentHistoryNativeInputs':26,'currentHistoryObservedDepfileInputs':349,'notCrossCrateAppCompilerGraph':True,'exactProductionSourceRebinding':CHANGED,'currentUiBindingSha256':sha(BACK if CURRENT_BACK else VIEWPORT if CURRENT_VIEWPORT else M0 if m0 else UI),'currentUiPassed':3 if CURRENT_BACK else 5 if m0 else 56,'currentUiSkipped':0,'typescriptExitCode':0,'currentUiAfter':m0['sourceSha256'] if m0 else ui['after'],'currentUiBindingScope':m0['scope'] if CURRENT_BACK else 'M0 four declared inputs and five necessary cases; HomeSurface has no retrospective full before graph' if m0 else ui['scope'],'reusedHistoricalUiBindingSha256':sha(UI),'reusedHistoricalUiPassed':56,'reusedHistoricalUiReexecuted':False,'reusedHistoricalUiExactInputs':len(ui['after'])-len(differences),'exactHistoricalUiDifferences':differences,'metadataSha256':sha(metadata),'androidApiSha256':sha(api),'appRegistrationSha256':sha(lib),'readonlyHistoryBranchBeforeMutableDispatch':True,'androidIpcMeasured':False,'fullM3Complete':False,'retainedMappingPrefixSha256':hashlib.sha256(prefix.encode()).hexdigest(),'buildAdapterSha256':sha(qa/'m3-bound-qa-build.py')}

if __name__=='__main__':
 assert Path.cwd().resolve()==ROOT.resolve()
 before=binding(ROOT,QA)
 if sys.argv[1:]==['--precheck']:
  print(json.dumps({'precheck':'PASS','historicalInputs':23,'unchangedCurrent':19,'explicitHistoricalDiff':before['exactHistoricalDiff'],'currentNativeInputs':26,'currentUiPassed':before['currentUiPassed'],'currentUiDeclaredInputs':len(before['currentUiAfter']),'historicalUiExactInputs':before['reusedHistoricalUiExactInputs'],'buildStarted':False}))
 else:
  assert not sys.argv[1:]
  # Keep original one-build inventory, resource/ownership, APK preservation,
  # signing and package validation. Correct its dated currentness field only.
  source=OLD.read_text(encoding='utf-8')
  source=replace_once(source,"'currentHistoricBusinessInputsMatched':True", "'historicalVersionInputsRechecked':True,'currentHistoryNativeInputsMatched':True")
  ns={'__file__':str(Path(__file__).resolve()),'__name__':'retained_original_build_main'}
  exec(compile(source,str(OLD)+':current-history-metadata','exec'),ns)
  ns['TAG']=TAG;ns['binding']=binding;ns['__file__']=str(Path(__file__).resolve())
  exit_code=ns['main']()
  assert binding(ROOT,QA)==before
  sys.exit(exit_code)
