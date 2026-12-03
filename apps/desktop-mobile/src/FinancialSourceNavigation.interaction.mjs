import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://financial-navigation.invalid'});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
let frames=null;globalThis.requestAnimationFrame=fn=>frames?(frames.push(fn),frames.length):setTimeout(()=>fn(0),0);globalThis.cancelAnimationFrame=clearTimeout;
globalThis.fetch=async()=>{throw Error('Offline Native receipt replay')};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {SecurityOverview}=await server.ssrLoadModule('/src/SecurityOverview.tsx');
const {readOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewTransport.ts');
const {ordinaryOverviewKey}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
const {cashSeriesKey}=await server.ssrLoadModule('/src/cashQualityRead.ts');
const file=process.env.NANFENG_SOURCE_NAVIGATION_RECEIPTS??'../../.runtime/account-analysis-implementation-20261105/thread81/navigation-receipts.json';
const wire=JSON.parse(readFileSync(file,'utf8'));
const base=await readOrdinaryOverview({},async()=>structuredClone(wire.base));
const rows=await Promise.all(wire.rows.map(async r=>({...r,reply:await readOrdinaryOverview({},async()=>structuredClone(r.reply))})));
const entry=wire.request.security,quarter=rows.find(r=>r.request.financial_query.kind==='independent_quarter');
const red=JSON.parse(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread80/native-source-navigation-red.json','utf8'));
assert.match(red.metrics,/-2\.3148934/);assert.equal(red.period,'2026-03-31');
let calls=[],hold=false,release;
window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
 if(command!=='ordinary_security_overview')throw Error('No external requests or writes in navigation replay');
 calls.push(structuredClone(request));
 if(request.security.id!==entry.id)throw Error('Other company intentionally has no supplied receipt');
 const q=request.financial_query??request.cash_query;
 if(!q)return structuredClone(base);
 const row=rows.find(r=>r.request.financial_query.kind===(q.kind??(q.window==='quarter'?'independent_quarter':'annual')));
 if(!row||q.known_ms!==row.request.financial_query.known_ms||q.as_of_ms!==row.request.financial_query.as_of_ms)throw Error('No captured result at this historical time');
 const reply=structuredClone(row.reply);
 if(hold&&request.cash_query&&!request.financial_query)return new Promise(ok=>{release=()=>ok(reply)});
 return reply;
}};
after(async()=>{await server.close();await browser.happyDOM.close()});
async function settle(fn=()=>{}){await act(async()=>{fn();await new Promise(r=>setTimeout(r,60))})}
async function scenario(body){
 browser.localStorage.clear();calls=[];hold=false;release=null;
 const storageKey=`nanfeng.cash-preferences.v1:${JSON.stringify([ordinaryOverviewKey('guest',entry),cashSeriesKey(quarter.request.financial_query.series)])}`;
 browser.localStorage.setItem(storageKey,JSON.stringify({version:1,nearZero:'1',applicability:'applicable'}));
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host),security=entry;
 const render=()=>root.render(h(SecurityOverview,{namespace:'guest',entry:security,initialPage:'财务指标',onBack(){},onResearch(){}}));
 const click=async label=>{const b=[...host.querySelectorAll('button')].find(e=>(e.textContent.trim()===label||e.getAttribute('aria-label')===label)&&!e.closest('[hidden]'));assert.ok(b,label);await settle(()=>b.click());await settle()};
 const input=async(label,value)=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await settle(()=>{Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}))})};
 try{await settle(render);await settle();await body({host,click,input,switchTo:async e=>{security=e;await settle(render);await settle()},remount:async()=>{await settle(()=>root.unmount());root=createRoot(host);await settle(render);await settle()}})}finally{await settle(()=>root.unmount());host.remove()}
}
test('real quarter metric source entry opens the exact official quarter, settings and times, then returns',async()=>scenario(async({host,click})=>{
 await click('独立季度');assert.match(host.querySelector('[aria-label="公司财务指标"]').textContent,/-2\.3148934/);
 await click('核对指标口径与来源');
 assert.equal(host.querySelector('[aria-label="现金质量期间截至"]').value,'2026-06-30');
 assert.match(host.querySelector('[aria-label="现金质量读取口径"]').textContent,/-2\.3148934/,'available per-share result remains visible when another field is missing');
 assert.match(host.querySelector('[aria-label="现金财报口径"]').selectedOptions[0].textContent,/Alibaba Group official quarterly PDF/);
 assert.equal(host.querySelector('[aria-label="现金质量行业适用性"]').value,'applicable');
 assert.equal(host.querySelector('[aria-label="现金质量近零阈值"]').value,'1');
 assert.equal(host.querySelector('[aria-label="现金质量知识截止 UTC"]').value,new Date(quarter.request.financial_query.known_ms).toISOString().slice(0,-1));
 assert.deepEqual(calls.findLast(r=>r.cash_query&&!r.financial_query).cash_query,quarter.request.cash_query);
 await click('返回原位置');assert.equal(host.querySelector('[aria-label="财务指标口径与来源"]').hidden,true);
 assert.match(host.querySelector('[aria-label="公司财务指标"]').textContent,/-2\.3148934/);
 assert.equal(document.activeElement?.textContent,'核对指标口径与来源');
 await click('年度');await click('核对指标口径与来源');
 assert.equal(host.querySelector('[aria-label="现金质量期间截至"]').value,'2026-03-31');
 assert.equal(host.querySelector('[aria-label="现金质量行业适用性"]').value,'unknown');
 assert.equal(host.querySelector('[aria-label="现金质量近零阈值"]').value,'');
}));
test('historical times travel only with this source visit; cumulative never borrows annual or quarter cash',async()=>scenario(async({host,click,input,remount})=>{
 await click('独立季度');const old='2026-08-21T00:00:00.000';
 await input('披露财报资料时点（UTC）',old);await input('披露财报知识时点（UTC）',old);
 await click('核对指标口径与来源');assert.equal(Date.parse(host.querySelector('[aria-label="现金质量知识截止 UTC"]').value+'Z'),Date.parse(old+'Z'));
 assert.equal(host.querySelector('[aria-label="现金质量期间截至"]').disabled,true);
 await click('返回原位置');await click('累计期间');const before=calls.length;await click('核对指标口径与来源');
 const sources=host.querySelector('[aria-label="财务指标口径与来源"]');assert.equal(sources.querySelector('[aria-label="当前现金质量结果"]'),null,'cumulative selection must not present an annual or quarter result');
 assert.match(sources.querySelector('.cash-snapshot-sources').textContent,/年度 · 2026-03-31/,'archived annual records remain available without becoming the selected result');
 assert.equal(host.querySelector('[aria-label="现金质量期间截至"]').value,'');assert.ok(calls.slice(before).every(r=>!r.cash_query));
 await remount();await click('独立季度');await click('核对指标口径与来源');
 assert.notEqual(host.querySelector('[aria-label="现金质量知识截止 UTC"]').value,old);
 assert.ok(Object.values(browser.localStorage).every(v=>!String(v).includes(old)));
}));
test('late source read cannot reopen a closed panel or cross a company boundary',async()=>scenario(async({host,click,switchTo})=>{
 await click('独立季度');hold=true;await click('核对指标口径与来源');assert.ok(release);
 await click('返回原位置');await switchTo({...entry,id:'US:MSFT:USD:stock',symbol:'MSFT',venue:'US',currency:'USD',name:'微软'});
 await settle(()=>release());assert.equal(host.querySelector('[aria-label="财务指标口径与来源"]').hidden,true);
 assert.doesNotMatch(host.querySelector('[aria-label="公司财务指标"]').textContent,/-2\.3148934|2026-06-30/);
}));

test('an old scheduled source scroll cannot focus the next company',async()=>scenario(async({host,click,switchTo})=>{
 await click('独立季度');frames=[];
 try{await click('核对指标口径与来源');await switchTo({...entry,id:'US:MSFT:USD:stock',symbol:'MSFT',venue:'US',currency:'USD',name:'微软'});
  const pending=frames;frames=null;await settle(()=>pending.forEach(fn=>fn(0)));
  assert.notEqual(document.activeElement,host.querySelector('[aria-label="财务指标口径与来源"] h2'));
  assert.equal(host.querySelector('[aria-label="财务指标口径与来源"]').hidden,true);
 }finally{frames=null}
}));
