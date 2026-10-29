// Runs only with a successful, complete public Native DTO. IPC bridge is simulated.
import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {isDeepStrictEqual} from 'node:util';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const path=process.env.NF_RECOVERED_NAV_NATIVE_DTO;
assert.ok(path,'Successful real Native pages DTO is required; never create a positive list fixture');
const native=JSON.parse(readFileSync(path,'utf8'));
assert.equal(native.sameMonthRevisions,101);assert.equal(native.distinctMonths,1);
assert.equal(native.coldRuntimeDropped,true);assert.equal(native.formalFinanceUnchanged,true);
assert.deepEqual(native.pages.map(p=>p.broker_nav_recovered.rows.length),[100,1,0]);
assert.ok(JSON.stringify(native.persistedBefore)===JSON.stringify(native.persistedRecovered),'Actual cold persisted rows must match');
const records=native.pages.slice(0,2).flatMap(p=>p.broker_nav_recovered.rows);
assert.equal(new Set(records.map(v=>v.receipt.id)).size,101);
for(const [i,v] of records.entries()){
 assert.equal(v.receipt.owner,native.owner);assert.equal(v.receipt.status,'unknown');
 assert.ok(JSON.stringify(v.receipt)===JSON.stringify(native.generated[i].receipt),'Native generated and recovered JSON must match');
 const stored=native.persistedRecovered[i];assert.equal(createHash('sha256').update(stored.receipt_bytes).digest('hex'),stored.receipt_sha);
 assert.ok(isDeepStrictEqual(JSON.parse(stored.receipt_bytes),v.receipt),'Stored original bytes and Native visible values must match without reordering the hash input');
}
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {RecoveryPanel}=await server.ssrLoadModule('/src/RecoveryPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('normal recovery list consumes real cold pages 100 then 1, total 101 unique originals',async()=>{
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container),calls=[],consumed=[];
 const request=async op=>{
  const index=calls.length;assert.ok(index<2);assert.deepEqual(op,{action:'broker_nav_recovered_list',after:index===0?null:native.pages[0].broker_nav_recovered.next});calls.push(op);
  return native.pages[index];
 };
 const click=async label=>act(async()=>{const b=[...container.querySelectorAll('button')].find(x=>x.textContent===label);assert.ok(b&&!b.disabled);b.click();await new Promise(r=>setTimeout(r,0));});
 const check=index=>{
  const views=native.pages[index].broker_nav_recovered.rows;
  assert.equal(container.querySelectorAll('[aria-label^="恢复NAV回执 "]').length,views.length);
  for(const v of views){const row=container.querySelector(`[aria-label="恢复NAV回执 ${v.receipt.id}"]`);assert.ok(row);assert.ok(row.querySelector('pre').textContent===JSON.stringify(v.receipt,null,2),'Visible original JSON must match actual Native receipt');consumed.push(v.receipt.id);}
 };
 try{
  await act(async()=>root.render(h(RecoveryPanel,{owner:native.owner,candidate:native.candidate,blocked:false,request})));
  await click('列出恢复库NAV回执');check(0);await click('读取下一页NAV历史');check(1);
  assert.equal(calls.length,2);assert.equal(consumed.length,101);assert.equal(new Set(consumed).size,101);
  assert.ok(![...container.querySelectorAll('button')].some(b=>b.textContent==='读取下一页NAV历史'));
 }finally{await act(async()=>root.unmount());container.remove();}
});
