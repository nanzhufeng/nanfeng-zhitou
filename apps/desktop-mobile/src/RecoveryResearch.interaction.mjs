import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {RecoveryPanel}=await server.ssrLoadModule('/src/RecoveryPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});

test('recovery research preview keeps missing counts unknown and result uses the opened workspace receipt',async()=>{
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
 const summary={research_originals:1,research_evidence:2,research_candidates:2,research_publications:2,research_decisions:0,research_report_caches:4};
 const location='D:\\isolated\\recovered\\research-fixture';
 let withSummary=false,candidate=null,openedSummary=summary;
 const request=async operation=>{
  if(operation.action==='recovery_prepare')return {recovery_preview:{token:'synthetic-token',authority:'fixture',principal:'fixture-owner',target:location,manifest:{schema_version:1,data_version:1,algorithm_version:1},accounts:[],source_files:0,cash_checks:0,holding_checks:0,liability_events:0,...(withSummary?{research:summary}:{})}};
  if(operation.action==='recovery_confirm'||operation.action==='recovery_open'&&operation.workspace){candidate='research-fixture';return {unlocked:true,readonly:true,location,recovery_research:openedSummary};}
  if(operation.action==='recovery_open'){candidate=null;return {unlocked:true,readonly:false,location:'D:\\isolated\\main'};}
  if(operation.action==='recovery_list')return {recovery_workspaces:[{id:'research-fixture',location}]};
  if(operation.action==='recovery_cancel')return {};
  throw Error('Unexpected synthetic request');
 };
 const render=()=>act(async()=>root.render(h(RecoveryPanel,{blocked:false,candidate,request})));
 const click=async text=>{const b=[...container.querySelectorAll('button')].find(x=>x.textContent.trim()===text);assert(b&&!b.disabled,text);await act(async()=>b.click());};
 const input=async(value)=>{const e=container.querySelector('[aria-label="单独保管的恢复码"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}));});};
 try{
  await render();
  const file=container.querySelector('[aria-label="选择已有加密备份"]');
  Object.defineProperty(file,'files',{value:[new window.File(['synthetic'],'sample.nfzbkp')],configurable:true});
  await act(async()=>file.dispatchEvent(new window.Event('change',{bubbles:true})));
  await input('synthetic-only');await click('验证备份并预览');
  assert.match(container.querySelector('[aria-label="恢复预检研究摘要"]').textContent,/研究原件 未提供.*正式研究版本 未提供/);
  await click('取消恢复预览');withSummary=true;
  await input('synthetic-only');await click('验证备份并预览');
  assert.match(container.querySelector('[aria-label="恢复预检研究摘要"]').textContent,/研究原件 1.*正式研究版本 2.*研究报告缓存 4/);
  assert.equal(container.querySelector('[aria-label="单独保管的恢复码"]').value,'');
  await act(async()=>container.querySelector('[aria-label="恢复确认预览"] input[type=checkbox]').click());
  await click('确认恢复并打开只读工作区');await render();
  assert.match(container.querySelector('[aria-label="已打开恢复库研究摘要"]').textContent,/正式研究版本 2/);
  await click('列出已恢复工作区');
  const workspace=container.querySelector('[aria-label="只读恢复工作区 research-fixture"]');
  assert.ok(workspace,'a concise workspace identity should precede its technical directory');
  const directory=workspace.querySelector('details');
  assert.ok(directory,'the exact directory remains available in details');
  assert.equal(directory.open,false,'long internal paths are collapsed by default');
  assert.equal(directory.querySelector('.vault-location').textContent,location);
  openedSummary={...summary,research_publications:3};
  await click('打开恢复工作区 research');await render();
  assert.match(container.querySelector('[aria-label="已打开恢复库研究摘要"]').textContent,/正式研究版本 3/,'reopen must use its fresh audited receipt');
  openedSummary=undefined;await click('打开恢复工作区 research');await render();
  assert.match(container.querySelector('[aria-label="已打开恢复库研究摘要"]').textContent,/正式研究版本 未提供/,'missing receipt fields cannot reuse the old count');
  await click('返回当前账本');await render();
  assert.equal(container.querySelector('[aria-label="已打开恢复库研究摘要"]'),null);
 }finally{await act(async()=>root.unmount());container.remove();}
});

for(const exitEarly of [false,true])test(`private recovery owns the complete async file read${exitEarly?' and sends nothing after unmount':''}`,async()=>{
 // Explicitly synthetic bytes and preview. This exercises production File I/O
 // scheduling, not encryption validation, a real backup, or Android recovery.
 const bytes=new Uint8Array([1,2,3,4]);let release;
 const read=new Promise(resolve=>{release=resolve}),calls=[];
 const file=new window.File([bytes],'synthetic-scheduling.nfzbkp');let reads=0;
 Object.defineProperty(file,'arrayBuffer',{value:()=>{reads++;return read}});
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const request=async op=>{calls.push(op);if(op.action==='recovery_cancel')return {};assert.equal(op.action,'recovery_prepare');return {recovery_preview:{token:'synthetic-pending',authority:'fixture',principal:'fixture-owner',target:'isolated',manifest:{schema_version:1,data_version:1,algorithm_version:1},accounts:[],source_files:0,cash_checks:0,holding_checks:0,liability_events:0}}};
 const flush=async fn=>act(async()=>{await fn?.();await new Promise(r=>setTimeout(r,5))});
 let mounted=true;
 try{
  await flush(()=>root.render(h(RecoveryPanel,{blocked:false,candidate:null,request})));
  const chooser=host.querySelector('[aria-label="选择已有加密备份"]');Object.defineProperty(chooser,'files',{value:[file],configurable:true});await flush(()=>chooser.dispatchEvent(new window.Event('change',{bubbles:true})));
  const code=host.querySelector('[aria-label="单独保管的恢复码"]');await flush(()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(code,'synthetic-only');code.dispatchEvent(new window.Event('input',{bubbles:true}))});
  const verify=[...host.querySelectorAll('button')].find(b=>b.textContent==='验证备份并预览');
  await flush(()=>verify.click());assert.equal(reads,1);assert.equal(calls.filter(c=>c.action==='recovery_prepare').length,0);
  if(exitEarly){await flush(()=>root.unmount());mounted=false;await flush(()=>release(bytes.buffer));assert.equal(calls.filter(c=>c.action==='recovery_prepare').length,0,'an unmounted recovery form must not submit a delayed old file');}
  else{
   assert.equal(verify.disabled,true,'the first file read must own the operation before any bridge request exists');
   assert.equal(chooser.disabled,true);assert.equal(code.disabled,true);
   assert.ok([...host.querySelectorAll('button')].every(b=>b.disabled),'source switching and list reads remain blocked during verification');
   await flush(()=>verify.click());assert.equal(reads,1);
   await flush(()=>release(bytes.buffer));
   assert.deepEqual(calls.filter(c=>c.action==='recovery_prepare'),[{action:'recovery_prepare',raw:[1,2,3,4],recovery_code:'synthetic-only'}]);
   assert.ok(host.querySelector('[aria-label="恢复确认预览"]'));assert.equal(code.value,'');
   assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='确认恢复并打开只读工作区').disabled,true);
  }
 }finally{release(bytes.buffer);if(mounted)await flush(()=>root.unmount());host.remove()}
});
