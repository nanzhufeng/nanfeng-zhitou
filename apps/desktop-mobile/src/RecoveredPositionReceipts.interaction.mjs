import assert from 'node:assert/strict';import {test,after} from 'node:test';import {readFileSync} from 'node:fs';import {Window} from 'happy-dom';import {createServer} from 'vite';
const dto=JSON.parse(readFileSync(process.env.NF_POSITION_NATIVE_DTO,'utf8'));const response=dto.recovered_position_response;assert.ok(response?.readonly&&response.unlocked);assert.equal(response.broker_position_recovered.rows.length,9);const candidate=response.location.split(/[\\/]/).pop();
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});const {RecoveryPanel}=await server.ssrLoadModule('/src/RecoveryPanel.tsx');after(async()=>{await server.close();await window.happyDOM.close()});
async function click(c){const b=[...c.querySelectorAll('button')].find(x=>x.textContent==='列出恢复库持仓回执');assert.ok(b);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))})}
test('normal recovery panel lists actual Native archived receipts without live source and enters exact readonly detail',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 try{await act(async()=>root.render(h(RecoveryPanel,{owner:dto.owner,candidate,blocked:false,request:async op=>{calls.push(op);assert.deepEqual(op,{action:'broker_position_recovered_list',after:null});return structuredClone(response)}})));await click(c);
  const entries=[...c.querySelectorAll('details')].filter(x=>x.getAttribute('aria-label')?.startsWith('恢复持仓回执 '));assert.equal(entries.length,9);assert.equal(calls.length,1);
  for(const view of response.broker_position_recovered.rows){const entry=entries.find(x=>x.getAttribute('aria-label')==='恢复持仓回执 '+view.receipt.id);assert.ok(entry);entry.open=true;const original=entry.querySelector('[aria-label="持仓回执原件与来源明细"]');assert.ok(original);assert.equal(original.open,false);original.open=true;assert.deepEqual(JSON.parse(entry.querySelector('pre').textContent),view.receipt);if(view.receipt.cost_proof.cost_status==='unknown')assert.ok(entry.textContent.includes('unknown'));}
  const panel=c.querySelector('[aria-label="恢复库已归档持仓回执"]');assert.ok(panel);assert.equal([...panel.querySelectorAll('button')].length,1);assert.equal(panel.querySelector('input'),null);assert.ok(panel.textContent.includes('不需要活跃券商来源或网络'));
 }finally{await act(async()=>root.unmount());c.remove()}
});
for(const kind of ['foreign_owner','not_readonly'])test('recovered receipt list rejects '+kind,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const invalid=structuredClone(response);if(kind==='foreign_owner')invalid.broker_position_recovered.rows[0].receipt.owner='other-owner';else invalid.readonly=false;
 try{await act(async()=>root.render(h(RecoveryPanel,{owner:dto.owner,candidate,blocked:false,request:async()=>invalid})));await click(c);assert.ok(c.textContent.includes('恢复库持仓回执未核实'));assert.equal(c.querySelector('pre'),null)}finally{await act(async()=>root.unmount());c.remove()}
});
test('owner change and asset lock discard old content and late readonly receipt reply',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let finish;
 const request=()=>new Promise(resolve=>{finish=resolve});
 try{await act(async()=>root.render(h(RecoveryPanel,{owner:dto.owner,candidate,blocked:false,request})));await click(c);
  await act(async()=>root.render(h(RecoveryPanel,{owner:'other-owner',candidate,blocked:false,request})));await act(async()=>{finish(structuredClone(response));await new Promise(r=>setTimeout(r,0))});assert.equal(c.querySelector('pre'),null);
  await act(async()=>root.render(h(RecoveryPanel,{owner:dto.owner,candidate,blocked:false,request:async()=>structuredClone(response)})));await click(c);assert.ok(c.querySelector('pre'));
  await act(async()=>root.render(h(RecoveryPanel,{owner:dto.owner,candidate:null,blocked:false,request})));assert.equal(c.querySelector('[aria-label="恢复库已归档持仓回执"]'),null);assert.equal(c.querySelector('pre'),null);
 }finally{await act(async()=>root.unmount());c.remove()}
});
