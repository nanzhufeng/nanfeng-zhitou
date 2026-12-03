import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://aligned-financial.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
globalThis.requestAnimationFrame=fn=>setTimeout(()=>fn(0),0);globalThis.cancelAnimationFrame=clearTimeout;
globalThis.fetch=async()=>{throw Error('Network disabled for Native receipt replay')};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {CompanyFinancialMetrics}=await server.ssrLoadModule('/src/CompanyFinancials.tsx');
const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
const {readOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewTransport.ts');
const wire=JSON.parse(readFileSync(process.env.NANFENG_ALIGNED_FINANCIAL_RECEIPTS,'utf8'));
const receipts=await Promise.all(wire.map(async r=>({...r,reply:await readOrdinaryOverview({},async()=>structuredClone(r.reply))})));
const entry=wire[0].request.security,base=structuredClone(receipts[0].reply);
base.cash_view.checked_ms=wire[0].request.financial_query.as_of_ms;
const data=checkedOrdinaryOverview('guest',entry,base);
const {useCashPreferences}=await server.ssrLoadModule('/src/useCashPreferences.ts');
const {ordinaryOverviewKey}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
async function configure(options){const host=document.createElement('div'),root=createRoot(host);let preferences;function Settings(){preferences=useCashPreferences(ordinaryOverviewKey('guest',entry),data.cash.snapshots[0].series);return null}try{await settle(()=>root.render(h(Settings)));await settle(()=>preferences.setValues(options))}finally{await settle(()=>root.unmount())}}
const calls=[];let mode='',held,release;
window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
 assert.equal(command,'ordinary_security_overview');calls.push(request);
 const kind=request.financial_query?.kind??(request.cash_query?.window==='quarter'?'independent_quarter':'annual');
 const source=receipts.find(r=>r.request.financial_query.kind===kind&&(!request.cash_query||r.request.cash_query.near_zero===request.cash_query.near_zero&&r.request.cash_query.applicability===request.cash_query.applicability));
 assert.ok(source,'every query uses a captured Native result');
 if(request.financial_query)assert.deepEqual(request.financial_query,source.request.financial_query);
 if(request.cash_query)assert.deepEqual(request.cash_query,source.request.cash_query);
 const result=structuredClone(source.reply);
 if(mode==='wrong-cash')result.cash_quality.query.known_ms--;
 if(mode==='hold-annual'&&kind==='annual'){held=request;return new Promise(ok=>{release=()=>ok(result)})}
 return result;
}};
after(async()=>{await server.close();await browser.happyDOM.close()});
async function settle(fn=()=>{}){await act(async()=>{fn();await new Promise(r=>setTimeout(r,35))})}
async function mount(body){calls.length=0;mode='';held=null;release=null;const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let options={nearZero:'1',applicability:'applicable'},active=true;
 await configure(options);calls.length=0;
 const render=()=>root.render(h(CompanyFinancialMetrics,{namespace:'guest',entry,data,active,cash:{values:options},onSources(){}}));
 const click=label=>{const b=[...host.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(b,label);b.click()};
 try{await settle(render);await settle();await body({host,click,rerender:async(patch)=>{options={...options,...patch};await configure(options);await settle(render);await settle()},setActive:async(value)=>{active=value;await settle(render)}})}finally{await settle(()=>root.unmount());host.remove()}
}
test('one checked read supplies matching annual and quarterly disclosed plus cash metrics',async()=>mount(async({host,click})=>{
 assert.match(host.textContent,/17\.95/);assert.match(host.textContent,/8\.98792433/);
 assert.equal(calls.length,1,'one selected result must not wait for a second complete archive read');assert.ok(calls[0].financial_query&&calls[0].cash_query);
 await settle(()=>click('独立季度'));await settle();assert.match(host.textContent,/4\.92/);assert.match(host.textContent,/2\.50241741/);assert.equal(calls.length,2);assert.equal(calls[1].cash_query.window,'quarter');
 await settle(()=>click('累计期间'));assert.doesNotMatch(host.textContent,/4\.92|2\.50241741|8\.98792433/);assert.equal(calls.length,2);
}));
test('near-zero and applicability changes use exact original Native queries and keep EPS independent',async()=>mount(async({host,rerender})=>{
 await rerender({nearZero:'1000000000000'});assert.match(host.textContent,/17\.95/);assert.match(host.textContent,/分母近零/);assert.ok(calls.at(-1).financial_query&&calls.at(-1).cash_query);
 await rerender({nearZero:'1',applicability:'unknown'});assert.match(host.textContent,/17\.95/);assert.doesNotMatch(host.textContent,/8\.98792433/);
 await rerender({nearZero:''});assert.match(host.textContent,/17\.95/);assert.doesNotMatch(host.textContent,/8\.98792433/);assert.equal(calls.at(-1).cash_query,undefined);
}));
test('a cash receipt for another knowledge time is rejected while checked EPS remains readable',async()=>mount(async({host,click})=>{
 mode='wrong-cash';await settle(()=>click('独立季度'));await settle();assert.match(host.textContent,/4\.92/);assert.doesNotMatch(host.textContent,/2\.50241741/);assert.match(host.textContent,/未能核对/);
}));
test('late combined annual response cannot replace a newer quarter or restore a hidden page',async()=>mount(async({host,click,setActive})=>{
 await settle(()=>click('独立季度'));await settle();mode='hold-annual';await settle(()=>click('年度'));assert.ok(held);
 await settle(()=>click('独立季度'));await settle();await setActive(false);await settle(()=>release());assert.match(host.textContent,/4\.92/);assert.doesNotMatch(host.textContent,/17\.95|8\.98792433/);
}));
test('an explicit time newer than the prior overview is checked against the fresh Native read',async()=>{
 calls.length=0;mode='';const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const {useReportedFinancials}=await server.ssrLoadModule('/src/useReportedFinancials.ts');
 const previous={...data,cash:{...data.cash,checked_ms:data.cash.checked_ms-1}};let read,active=false;
 function Probe(){read=useReportedFinancials('guest',entry,previous,active);return h('output',null,JSON.stringify({eps:read.saved?.result.supplement?.draft.values.diluted_eps,cash:read.alignedCash.outcome?.values?.per_share.value}))}
 await configure({nearZero:'1',applicability:'applicable'});calls.length=0;
 try{await settle(()=>root.render(h(Probe)));const time=new Date(data.cash.checked_ms).toISOString().slice(0,-1);
  await settle(()=>read.setValues({asof:time,known:time}));active=true;await settle(()=>root.render(h(Probe)));await settle();
  assert.equal(calls.length,1);assert.deepEqual(calls[0].cash_query,receipts[0].request.cash_query);assert.match(host.textContent,/17\.95/);assert.match(host.textContent,/8\.98792433/);
 }finally{await settle(()=>root.unmount());host.remove()}
});
