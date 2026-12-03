import {after,test} from 'node:test';
import assert from 'node:assert/strict';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {sourceAccount,sourceProfile,sourceFundView,sourceItem} from './testFixtures/fund-source-local.mjs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>e.click())}
const specs=[{kind:'pending',action:'fund_pending_source_page',key:'fund_pending_source_page',read:'读取待确认申购来源历史',older:'读取更早申购来源',newer:'返回较新申购来源',scope:'申购来源历史'}, {kind:'redemption',action:'fund_pending_redemption_source_page',key:'fund_pending_redemption_source_page',read:'读取赎回份额来源历史',older:'读取更早赎回来源',newer:'返回较新赎回来源',scope:'赎回份额来源历史'},{kind:'actual',action:'fund_settlement_source_page',key:'fund_settlement_source_page',read:'读取实际现金来源历史',older:'读取更早实际来源',newer:'返回较新实际来源',scope:'实际现金来源历史'}];
async function mount(spec,response){const calls=[],c=document.createElement('div');document.body.append(c);const root=createRoot(c);const request=async o=>{calls.push(o);if(o.action==='fund_view'||o.action==='fund_cancel')return {fund_view:sourceFundView};if(o.action===spec.action){assert.equal(o.account,sourceAccount);assert.equal(o.profile_id,sourceProfile);return {[spec.key]:response(o)}}throw Error(o.action)};await act(async()=>root.render(h(FundPanel,{readonly:false,request})));await change(c,'本地基金账户',sourceAccount);return {c,calls,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
for(const spec of specs)test(`${spec.kind} forward history cannot overlap any earlier source evidence`,async()=>{
 const first=Array.from({length:30},(_,i)=>sourceItem(spec.kind,i+1)),older=sourceItem(spec.kind,31);let valid=false;
 const {c,calls,close}=await mount(spec,o=>o.before?{rows:valid?[older]:[first[0],older],next_before:null}:{rows:first,next_before:first.at(-1).receipt.id});
 try{await click(c,spec.read);const scope=()=>c.querySelector(`[aria-label="${spec.scope}"]`);assert.match(scope().textContent,/本页 30 条/);await click(c,spec.older);assert.match(scope().textContent,/本页 30 条/,'last valid page survives overlapping reply');assert.match(c.textContent,/历史读取失败/);valid=true;await click(c,spec.older);assert.match(scope().textContent,/本页 1 条/);assert.ok(scope().textContent.includes(older.receipt.id));await click(c,spec.newer);assert.match(scope().textContent,/本页 30 条/);assert.equal(calls.some(o=>/confirm|prepare/.test(o.action)),false)}finally{await close()}
});
test('pending current comparison cannot move behind its frozen review knowledge',async()=>{
 let valid=true;const {c,close}=await mount(specs[0],()=>{const row=sourceItem('pending');if(!valid){row.current.known_ms='1767571200000';row.current_agreement.known_ms=row.current.known_ms}return {rows:[row],next_before:null}});
 try{await click(c,specs[0].read);valid=false;await click(c,specs[0].read);assert.match(c.textContent,/申购历史读取失败/,'stale current result rejected');assert.match(c.querySelector('[aria-label="申购来源历史"]').textContent,/2026-01-06/)}finally{await close()}
});
test('pending next cursor must belong to the last record of a full bounded page',async()=>{
 let valid=true;const rows=Array.from({length:30},(_,i)=>sourceItem('pending',i+1));const {c,close}=await mount(specs[0],()=>({rows,next_before:valid?rows.at(-1).receipt.id:'foreign-page-cursor'}));
 try{await click(c,specs[0].read);valid=false;await click(c,specs[0].read);assert.ok(c.textContent.includes('申购历史读取失败'));assert.match(c.querySelector('[aria-label="申购来源历史"]').textContent,/本页 30 条/)}finally{await close()}
});
