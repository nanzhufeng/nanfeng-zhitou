import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://cash-preferences.invalid'});
for(const n of ['window','document','HTMLElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
globalThis.fetch=async()=>{throw Error('Offline original receipt replay')};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {useCashQuality}=await server.ssrLoadModule('/src/useCashQuality.ts');
const {useReportedFinancials}=await server.ssrLoadModule('/src/useReportedFinancials.ts');
const {cashSeriesKey}=await server.ssrLoadModule('/src/cashQualityRead.ts');
const {parseSearch}=await server.ssrLoadModule('/src/publicMarket.ts');
const entry=parseSearch(readFileSync('src/fixtures/sec-disclosures-20261102/alibaba/search.json','utf8')).find(e=>e.symbol==='9988.HK');
const snapshots=JSON.parse(readFileSync('src/fixtures/cash-preferences/native-series.json','utf8')).snapshots;
const data={cash:{scope:snapshots[0].series.scope,checked_ms:Date.now(),snapshots},loading:false};
let cash,reported,period,namespace,currentEntry,currentData,calls=[];
window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{calls.push(request);throw Error('Read seam: only inspecting the issued query; no fabricated financial result')}};
function Probe(){cash=useCashQuality(namespace,currentEntry,currentData,false,period);reported=useReportedFinancials(namespace,currentEntry,currentData,true);return h('output',null,cash.values.nearZero)}
async function settle(fn=()=>{}){await act(async()=>{fn();await new Promise(r=>setTimeout(r,10))})}
async function scenario(body){browser.localStorage.clear();calls=[];period='年度';namespace='guest';currentEntry=entry;currentData=data;const host=document.createElement('div');document.body.append(host);let root=createRoot(host);const render=()=>settle(()=>root.render(h(Probe)));const remount=async()=>{await act(()=>root.unmount());root=createRoot(host);await render()};try{await render();await body({render,remount})}finally{await act(()=>root.unmount());host.remove()}}
after(async()=>{await server.close();await browser.happyDOM.close()});
test('explicit cash choices survive remount, while historical query times do not',async()=>scenario(async({remount})=>{
 await settle(()=>cash.setValues({nearZero:'7.5',applicability:'applicable',asof:'2026-08-21T00:00',known:'2026-08-21T00:00'}));
 assert.equal(cash.values.nearZero,'7.5');await remount();
 assert.equal(cash.values.nearZero,'7.5');assert.equal(cash.values.applicability,'applicable');assert.notEqual(cash.values.known,'2026-08-21T00:00');
}));
test('annual and official quarter settings are independent and metrics resolve their own series',async()=>scenario(async({render})=>{
 await settle(()=>cash.setValues({nearZero:'7.5',applicability:'applicable'}));
 await settle(()=>reported.setValues({kind:'independent_quarter',series:'',end:''}));
 assert.equal(calls.at(-1).financial_query.kind,'independent_quarter');assert.equal(calls.at(-1).cash_query,undefined,'quarter must not borrow annual settings');
 period='季度';await render();assert.equal(cash.values.nearZero,'');assert.equal(cash.values.applicability,'unknown');
 await settle(()=>cash.setValues({nearZero:'2',applicability:'reit'}));
 assert.equal(calls.at(-1).cash_query.near_zero,'2');assert.equal(calls.at(-1).cash_query.applicability,'reit');
 period='年度';await render();assert.equal(cash.values.nearZero,'7.5');assert.equal(cash.values.applicability,'applicable');
 assert.equal(calls.at(-1).cash_query.near_zero,'2','metrics quarter keeps its own choice even when cash page changes');
}));
test('namespace, company and every series identity dimension isolate settings',async()=>scenario(async({render})=>{
 await settle(()=>cash.setValues({nearZero:'7.5',applicability:'applicable'}));
 namespace='other';await render();assert.equal(cash.values.nearZero,'');namespace='guest';await render();assert.equal(cash.values.nearZero,'7.5');
 currentEntry={...entry,id:entry.id+'-other'};await render();assert.equal(cash.values.nearZero,'');currentEntry=entry;
 for(const field of ['currency','accounting_basis','share_basis','fiscal_definition','provider','income_comparable','owner','catalog','entity']){
  const copy=structuredClone(snapshots[0]);if(field in copy.series.scope)copy.series.scope[field]='f'.repeat(32);else copy.series[field]=field==='income_comparable'?!copy.series[field]:field==='currency'?'USD':copy.series[field]+' other';
  currentData={...data,cash:{...data.cash,snapshots:[copy]}};await render();assert.equal(cash.values.nearZero,'',field);
 }
 currentData=data;await render();assert.equal(cash.values.nearZero,'7.5');
}));
test('explicit empty and unknown replace saved choices; corrupt storage can be corrected',async()=>scenario(async({remount})=>{
 await settle(()=>cash.setValues({nearZero:'7.5',applicability:'applicable'}));
 await settle(()=>cash.setValues({nearZero:'',applicability:'unknown'}));await remount();assert.equal(cash.values.nearZero,'');assert.equal(cash.values.applicability,'unknown');
 const keys=Object.keys(browser.localStorage);assert.equal(keys.length,1);browser.localStorage.setItem(keys[0],'{broken');await remount();assert.equal(cash.values.nearZero,'');
 await settle(()=>cash.setValues({nearZero:'3',applicability:'financial'}));await remount();assert.equal(cash.values.nearZero,'3');assert.equal(cash.values.applicability,'financial');
 assert.ok(!browser.localStorage.getItem(keys[0]).includes('known'));
}));
test('a failed storage write keeps explicit input and reports failure until a real retry succeeds',async()=>scenario(async({remount})=>{
 const original=Object.getOwnPropertyDescriptor(window,'localStorage'),storage=window.localStorage;
 try{Object.defineProperty(window,'localStorage',{configurable:true,value:{getItem:storage.getItem.bind(storage),setItem:()=>{throw Error('quota')}}});await settle(()=>cash.setValues({nearZero:'4',applicability:'applicable'}));assert.equal(cash.values.nearZero,'4');assert.match(cash.error,/尚未保存/)}finally{if(original)Object.defineProperty(window,'localStorage',original);else delete window.localStorage}
 await settle(()=>cash.setValues({nearZero:'4'}));assert.equal(cash.error,'');await remount();assert.equal(cash.values.nearZero,'4');
}));
test('choosing between two annual providers never carries thresholds across the source selector',async()=>scenario(async({render})=>{
 await settle(()=>cash.setValues({nearZero:'7.5',applicability:'applicable'}));
 const other=structuredClone(snapshots[0]);other.series.provider='isolated alternative provider';currentData={...data,cash:{...data.cash,snapshots:[snapshots[0],other]}};
 await render();assert.equal(cash.selected,null);assert.equal(cash.values.nearZero,'');
 await settle(()=>cash.setValues({series:cashSeriesKey(other.series)}));assert.equal(cash.values.nearZero,'');
 await settle(()=>cash.setValues({nearZero:'9',applicability:'other_unsupported'}));
 await settle(()=>cash.setValues({series:cashSeriesKey(snapshots[0].series)}));assert.equal(cash.values.nearZero,'7.5');
 await settle(()=>cash.setValues({series:cashSeriesKey(other.series)}));assert.equal(cash.values.nearZero,'9');assert.equal(cash.values.applicability,'other_unsupported');
}));
