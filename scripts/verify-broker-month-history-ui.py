"""Bind the final bounded-history DTO/component seam; no Native or App rebuild."""
from pathlib import Path
import os,sys,json,hashlib,subprocess,re
root=Path(__file__).resolve().parent.parent
qa=root/'.runtime/android-identity-qa'
assert len(sys.argv)<=2
tag=sys.argv[1] if len(sys.argv)==2 else 'm3-history-final-ui-01a12f03'
assert re.fullmatch(r'[a-z0-9-]+',tag)
out=qa/(tag+'-binding.json');assert not out.exists()
prior=json.loads((qa/'m3-ledger-archive-final-binding-01a12ebd.json').read_text(encoding='utf-8'))
def sha(p):
 with Path(p).open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
dto=qa/'service/m3-history-native-cold-final-01a12f03-dto.json'
reuse={Path(v['path']).name:v for v in prior['reusedNativeDtoInputs']}
env={**os.environ,'NANFENG_M3_HISTORY_DTO':str(dto),'NODE_OPTIONS':'--max-old-space-size=2048'}
for name,file in [('NANFENG_M3_STANDARD_NATIVE_FIXTURE','m3-standard-native-01a11f52.json'),('NANFENG_M3_MIXED_NATIVE_FIXTURE','m3-mixed-month-final-native-01a12b2a-dto.json'),('NANFENG_M3_MIXED_TRADES_NATIVE_FIXTURE','m3-mixed-trade-fixture-final-native-01a12b5f-dto.json')]:
 row=reuse[file];path=root/row['path'];assert sha(path)==row['sha256'];env[name]=str(path)
tests=['LedgerBrokerHistory.interaction.mjs','LedgerBrokerArchive.interaction.mjs','BrokerMonthSettings.interaction.mjs','BrokerMonthParsedSource.interaction.mjs']
production=['BrokerMonthSettings.tsx','BrokerTokenSettings.tsx','BrokerMonthParsedSource.tsx','BrokerMonthEconomicSource.tsx','Ledger.tsx','JournalDraftState.tsx','featureReviewCatalog.ts','FileFlow.tsx']
paths=[root/'apps/desktop-mobile/src'/f for f in [*tests,*production]]+[dto,*[Path(env[k]) for k in env if k.startswith('NANFENG_M3_') and k!='NANFENG_M3_HISTORY_DTO'],Path(__file__)]
before={str(p):sha(p) for p in paths};log=qa/(tag+'.log');tslog=qa/(tag+'-ts.log')
with log.open('xb') as stream:
 p=subprocess.run(['node',str(root/'scripts/run-node-test.mjs'),'--','--test','--test-concurrency=1',*[str(Path('src')/t) for t in tests]],cwd=root/'apps/desktop-mobile',env=env,stdout=stream,stderr=subprocess.STDOUT,creationflags=subprocess.CREATE_NO_WINDOW)
with tslog.open('xb') as stream:
 ts=subprocess.run(['node','--max-old-space-size=2048','node_modules/typescript/bin/tsc','--noEmit'],cwd=root/'apps/desktop-mobile',env=env,stdout=stream,stderr=subprocess.STDOUT,creationflags=subprocess.CREATE_NO_WINDOW)
after={str(p):sha(p) for p in paths};text=log.read_text(encoding='utf-8')
counts={}
for name in ('tests','pass','fail','skipped'):
 match=re.search(r'(?:ℹ|#) '+name+r' (\d+)',text)
 counts[name]=int(match.group(1)) if match else None
result={'scope':'normal Ledger bounded monthly history Native DTO + necessary adjacent component contracts','before':before,'after':after,'directDeclaredInputsStable':before==after,'notFullCompilerGraph':True,'counts':counts,'testExit':p.returncode,'typescriptExit':ts.returncode,'log':str(log),'logSha256':sha(log),'typescriptLog':str(tslog),'typescriptLogSha256':sha(tslog),'reusedHistoricalDtosNotNewNativeRuns':list(reuse.values()),'currentNativeDto':{'path':str(dto),'sha256':sha(dto)},'NodeHeapMiB':2048,'testConcurrency':1,'androidIpcMeasured':False,'AppRebuilt':False}
result['pass']=p.returncode==0 and ts.returncode==0 and before==after and counts['fail']==counts['skipped']==0 and counts['tests']==counts['pass']
out.write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps({k:result[k] for k in ['pass','counts','testExit','typescriptExit','directDeclaredInputsStable']}));sys.exit(0 if result['pass'] else 1)
