import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

// Exact archived Android79 records and its pre-existing public PDF, replayed
// locally. Reconstituting the original with the production parser below is not
// a new Native recovery/import receipt, and no data is submitted to Android.
const archived=readFileSync('../../.runtime/account-analysis-implementation-20261105/thread79/native-restarted.json');
assert.equal(createHash('sha256').update(archived).digest('hex'),'4d19f9f8d8dfc1836c7f063d0b365e5319b075838bf0300678132f6bf15a68cd');
const native=JSON.parse(archived),raw=new Uint8Array(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread76/quarter-source/alibaba-june-2026.pdf'));
const window=new Window({url:'http://quarter-recovery.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','Node','localStorage'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AlibabaQuarterImport}=await server.ssrLoadModule('/src/AlibabaQuarterImport.tsx');
const {buildAlibabaQuarter,alibabaQuarterSource}=await server.ssrLoadModule('/src/alibabaQuarterDisclosure.ts');
const {ordinaryOverviewKey}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
const {financialSupplementId}=await server.ssrLoadModule('/src/companyFinancialSupplement.ts');
const {parseSearch}=await server.ssrLoadModule('/src/publicMarket.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const entry=parseSearch(readFileSync(new URL('./fixtures/sec-disclosures-20261102/alibaba/search.json',import.meta.url),'utf8')).find(e=>e.symbol==='9988.HK');
const cash=native.cash.find(p=>p.period.end==='2026-06-30'),scope=cash.series.scope;
const data={key:ordinaryOverviewKey('guest',entry),loading:false,security:entry,cashCaptureAllowed:true,financialCaptureAllowed:true,research:{scope,facts:[]},cash:{scope,checked_ms:cash.recorded_ms,snapshots:native.cash},financial:{version:1,scope,checked_ms:cash.recorded_ms+10000000,supplements:native.financial}};
const plan=await buildAlibabaQuarter(data,raw,cash.observed_ms);
assert.equal(plan.original.fact.id,cash.source_record);
assert.equal(plan.original.fact.document_sha256,alibabaQuarterSource.sha256);
const {recorded_ms,...cashDraft}=cash;assert.deepEqual(plan.cash,cashDraft);
assert.deepEqual(plan.supplement,native.financial.at(-1).draft);
data.research.facts=[plan.original];
const key='nanfeng.alibaba-quarter.v1:'+data.key;
const checkpoint=JSON.stringify({version:1,pdf:Buffer.from(raw).toString('base64'),collected:cash.observed_ms,cashId:plan.cash.id,supplementId:plan.supplement.id,unknown:true});
async function settle(fn){await act(async()=>{await fn?.();await new Promise(r=>setTimeout(r,20))})}
function deferred(){let resolve;const promise=new Promise(r=>{resolve=r});return {promise,resolve}}

for(const interruptedBy of ['page','loading','inactive completion'])test(`original79 pending quarter resumes after ${interruptedBy} interrupts its local recovery read`,async()=>{
 window.localStorage.clear();window.localStorage.setItem(key,checkpoint);
 const originalDigest=crypto.subtle.digest,started=deferred(),release=deferred();let paused=false,active=true,saved=0;
 crypto.subtle.digest=async function(...args){if(!paused){paused=true;started.resolve();await release.promise}return originalDigest.apply(this,args)};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const render=()=>root.render(h(AlibabaQuarterImport,{namespace:'guest',entry,data,active,onSaved:()=>saved++}));
 try{
  await settle(render);await started.promise;
  if(interruptedBy==='loading'){
   data.loading=true;await settle(render);data.loading=false;await settle(render);
  }else{
   active=false;await settle(render);
   if(interruptedBy==='inactive completion')await settle(()=>release.resolve());
   active=true;await settle(render);
  }
  await settle(()=>release.resolve());
  for(let n=0;n<10&&!host.querySelector('[aria-label="阿里季度待确认财报"]');n++)await settle();
  assert.ok(host.querySelector('[aria-label="阿里季度待确认财报"]'),'returning while the previous read settles must resume the same pending original, not hide its recovery point');
  const button=[...host.querySelectorAll('button')].find(e=>e.textContent==='核对并继续同一季度记录');
  assert.ok(button,'unknown save state must remain unknown');assert.equal(button.disabled,true,'confirmation must be fresh');
  assert.equal(host.querySelector('[aria-label="已核对阿里季度原件及口径"]').checked,false);
  assert.equal(window.localStorage.getItem(key),checkpoint,'recovery alone does not replace or erase the original checkpoint');
  assert.equal(saved,0);assert.deepEqual(plan.supplement,native.financial.at(-1).draft);
 }finally{release.resolve();crypto.subtle.digest=originalDigest;await settle(()=>root.unmount());host.remove();window.localStorage.clear()}
});

test('original79 manual correction and explicit removal survive reimport without rewriting the first two records',async()=>{
 const history=native.financial.filter(p=>p.draft.cash_snapshot_id===cash.id),before=JSON.stringify(native);
 assert.equal(history.length,2);
 const manual={...structuredClone(plan.supplement),previous_id:plan.supplement.id,values:{...plan.supplement.values,cash_equivalents:'140000000000',diluted_eps:'0.45'}};
 const id=async draft=>{const {id,...body}=draft;return financialSupplementId(body)};
 manual.id=await id(manual);
 const removed={...structuredClone(manual),previous_id:manual.id};delete removed.values.total_equity;removed.id=await id(removed);
 const now=history.at(-1).recorded_ms;
 const records=[...history,{draft:manual,recorded_ms:now+1},{draft:removed,recorded_ms:now+2}];
 const local={...data,financial:{...data.financial,supplements:records}};
 const next=await buildAlibabaQuarter(local,raw,cash.observed_ms+1000);
 assert.deepEqual(next.supplement,removed);assert.equal(next.supplement.values.total_equity,undefined);
 assert.equal(next.supplement.values.cash_equivalents,'140000000000');assert.equal(next.supplement.values.diluted_eps,'0.45');
 assert.deepEqual(next.original,plan.original);assert.deepEqual(next.cash,cashDraft);assert.equal(JSON.stringify(native),before);
 if(process.env.NANFENG_QUARTER_REVISION_INPUT)writeFileSync(process.env.NANFENG_QUARTER_REVISION_INPUT,JSON.stringify({scope:'Local production parser + isolated real Store; manual edits are explicitly synthetic; not Android79 manual-edit acceptance',security:entry,original:plan.original,cash,originalHistory:history,manual:records[2],removed:records[3],reimport:next.supplement}));
});
