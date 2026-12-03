import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {writeFile} from 'node:fs/promises';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node','DOMParser'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.innerWidth=1280;globalThis.innerHeight=1000;globalThis.getComputedStyle=window.getComputedStyle.bind(window);
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {PrivateDraftContext}=await server.ssrLoadModule('/src/PrivateCandidateCheckpoint.tsx');
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const binary=process.env.NANFENG_PRIVATE_UI_RUNTIME;
test('research preview and comparison respect current reviewed inputs through private mobile Runtime and SQLCipher',{skip:!binary,timeout:process.env.NANFENG_RESEARCH_WALL_TTL?360000:60000},async()=>{
 const child=spawn(binary,['--private-opportunity','--private-summary-rpc'],{stdio:['pipe','pipe','pipe']});
 const queue=[],waiters=[],trace=[];let stderr='',serial=Promise.resolve(),outstanding=0;
 child.stderr.on('data',v=>stderr+=v);const exited=new Promise(resolve=>child.once('exit',resolve));
 createInterface({input:child.stdout}).on('line',line=>{if(!line.startsWith('{')){stderr+=line+'\n';return;}const v=JSON.parse(line);if(waiters.length)waiters.shift()(v);else queue.push(v)});
 const next=()=>queue.length?Promise.resolve(queue.shift()):new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(Error('RPC timeout '+stderr)),15000);waiters.push(v=>{clearTimeout(timer);resolve(v)})});
 const rpc=request=>{outstanding++;const task=serial.then(async()=>{child.stdin.write(JSON.stringify(request)+'\n');const reply=await next();trace.push({request:structuredClone(request),reply:structuredClone(reply)});if(reply.error)throw Error(reply.error);return request.control?reply:reply.finance}).finally(()=>outstanding--);serial=task.catch(()=>{});return task};
 const send=operation=>rpc(operation);
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);
 let mode='',ready,session=0;const wallClock=[],injections=[];
 const request=async operation=>{
  if(mode==='cancel-failure'&&operation.action==='research_finish'&&!operation.publish)throw Error('Synthetic cancel transport failure');
  const r=await send(operation);
  if(mode&&operation.action!=='research_view')injections.push({action:operation.action,mode});
  if(mode==='cancel-after'&&operation.action==='research_finish'&&!operation.publish)throw Error('Synthetic cancel response lost after Runtime accepted');
  if(mode.startsWith('compare-')&&operation.action==='research_compare'){const [side,field]=mode.slice(8).split(':');const c=r.research_comparison[side].frozen_candidate;if(['owner','catalog','entity'].includes(field))c.scope[field]='f'.repeat(32);else c[field]='alien';}
  if(mode.startsWith('preview-')&&operation.action==='research_prepare'){const p=r.research_preview,c=p.publication.frozen_candidate,field=mode.slice(8);if(field==='reason')p.publication.reason='unreviewed reason';else if(['owner','catalog','entity'].includes(field))c.scope[field]='f'.repeat(32);else c[field]='alien';}
  if(mode==='wrong-view'&&operation.action==='research_view')r.research_view.scope.entity='f'.repeat(32);
  return r;
 };
 const visible=e=>!e.closest('[hidden]');
 const button=text=>{const e=[...host.querySelectorAll('button')].find(e=>visible(e)&&(e.textContent.trim()===text||e.getAttribute('aria-label')===text));assert.ok(e,`${text}; status: ${[...host.querySelectorAll('[role="status"],[role="alert"]')].map(e=>e.textContent).join(' | ')}`);assert.equal(e.disabled,false,text);return e};
 async function settle(){for(let i=0;i<500;i++){await act(async()=>await new Promise(r=>setTimeout(r,2)));if(!outstanding){await act(async()=>{});if(!outstanding)return}}throw Error('UI did not settle')}
 async function click(text,burst=false){const e=button(text);await act(async()=>{e.click();if(burst)e.click()});await settle()}
 async function change(label,value){const e=[...host.querySelectorAll(`[aria-label="${label}"]`)].find(visible);assert.ok(e,label);assert.ok(!e.closest('fieldset')?.disabled,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))});await settle()}
 async function check(label){const e=[...host.querySelectorAll(`[aria-label="${label}"]`)].find(visible);assert.ok(e,label);await act(async()=>e.click());await settle()}
 let mapped;
 try{
  ready=await next();assert.equal(ready.ready,true);
  mapped=(await send({action:'accounts'})).securities.find(s=>s.instrument===ready.scope.entity);
  const selection={catalog:mapped.catalog,entity:mapped.instrument,thesis_id:'6'.repeat(32),branch:'main'};
  const scope=(await send({action:'research_view',selection})).research_view.scope;
  const initial=(await send({action:'research_view',selection})).research_view;
  const publication=initial.report.publications[0],candidate=publication.frozen_candidate;
  assert.ok(publication);
  async function publish(c){await send({action:'research_save',fact:{kind:'candidate',fact:c},authorized:true});const p=(await send({action:'research_prepare',candidate_id:c.id,reason:'核对合成分支'})).research_preview;return (await send({action:'research_finish',token:p.token,publish:true,confirmed:true})).research_publication}
  await publish({...candidate,id:'b'.repeat(32),branch:'bear',title:'独立风险分支',body:'回款放缓风险',created_ms:Date.now()});
  const pending={...candidate,id:'c'.repeat(32),base_publication:publication.id,title:'下一版候选',body:'新增未决风险',created_ms:Date.now()};
  await send({action:'research_save',fact:{kind:'candidate',fact:pending},authorized:true});
  const target={catalog:scope.catalog,entity:scope.entity,thesisId:selection.thesis_id,branch:'main',publicationId:publication.id};
  const client={scope:'private-scope-matrix',owner:ready.scope.owner,request:async operation=>{const r=await rpc({control:'private_draft',operation});return r.private_task_draft;}};
  const render=(targetOverride=target,revision=1)=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{readonly:false,securities:[mapped],request,frozenResearchRequest:{target:targetOverride,revision}})));
  await act(async()=>render());await settle();await click('读取此冻结研究版本');await click('按需编辑');
  const result=()=>host.querySelector('[aria-label="研究分支比较结果"]');
  const preview=()=>host.querySelector('[aria-label="研究发布预览"]');
  await change('左研究分支','main');await change('右研究分支','bear');await click('比较两个冻结分支');assert.ok(result());
  await change('右研究分支','missing');assert.ok(result()===null,'changed branch input must invalidate old comparison');
  await click('比较两个冻结分支');assert.ok(result()===null,'failed comparison must not display a prior result');
  // Mobile Runtime closes access after a rejected finance request; explicitly restore the synthetic offline session.
  await rpc({control:'reopen'});session++;
  await change('右研究分支','bear');for(const side of ['left','right'])for(const field of ['owner','catalog','entity','thesis_id','branch']){mode='compare-'+side+':'+field;await click('比较两个冻结分支');assert.ok(result()===null,'wrong '+field+' comparison must be rejected');}
  mode='';await click('比较两个冻结分支');assert.ok(result());
  await change('研究理由','初次理由');for(const field of ['owner','catalog','entity','thesis_id','branch','id','body','reason']){mode='preview-'+field;await click('预览人工发布');assert.ok(preview()===null,'wrong '+field+' preview must be rejected before review');}
  mode='';await click('预览人工发布');assert.ok(preview());await check('确认人工研究发布');
  await change('研究理由','修订后的理由');assert.ok(preview()===null,'editing reason must invalidate old preview and consent');
  await click('预览人工发布');assert.equal(host.querySelector('[aria-label="确认人工研究发布"]').checked,false);assert.match(preview().textContent,/修订后的理由/);
  mode='cancel-failure';await click('取消研究发布');assert.ok(preview(),'failed cancellation must retain the reviewed candidate until outcome is resolved');assert.equal(host.querySelector('[aria-label="确认人工研究发布"]').checked,false);
  mode='';await click('取消研究发布');assert.ok(preview()===null);
  assert.equal((await send({action:'research_view',selection})).research_view.report.publications.length,1);
  await click('预览人工发布');await check('确认人工研究发布');mode='cancel-after';await click('取消研究发布');
  assert.ok(preview());assert.equal(host.querySelector('[aria-label="确认人工研究发布"]').checked,false);
  assert.match(host.textContent,/取消结果未确认/);mode='';await click('读取研究报告');
  assert.equal((await send({action:'research_view',selection})).research_view.report.publications.length,1);
  await click('预览人工发布');assert.equal(host.querySelector('[aria-label="确认人工研究发布"]').checked,false);await click('取消研究发布');

  if(process.env.NANFENG_RESEARCH_WALL_TTL){
   await click('预览人工发布');await check('确认人工研究发布');
   const prepared=trace.findLast(x=>x.request.action==='research_prepare').reply.finance.research_preview;
   const started=Date.now(),deadline=prepared.prepared_ms+300100;
   console.log('TTL real clock wait started',JSON.stringify({prepared_ms:prepared.prepared_ms,started,deadline}));
   while(Date.now()<deadline)await new Promise(r=>setTimeout(r,Math.min(20000,deadline-Date.now())));
   const attempted=Date.now();assert.ok(attempted-prepared.prepared_ms>300000);
   await click('确认发布研究版本');assert.match(host.textContent,/发布状态待核对/);
   const failed=trace.findLast(x=>x.request.action==='research_finish'&&x.request.publish);
   assert.match(failed.reply.error,/已过期/);assert.equal(failed.request.token,prepared.token);
   const finishCount=trace.filter(x=>x.request.action==='research_finish'&&x.request.publish).length;
   await rpc({control:'reopen'});session++;await click('读取研究报告');assert.match(host.textContent,/未找到本次正式版本/);
   assert.equal(trace.filter(x=>x.request.action==='research_finish'&&x.request.publish).length,finishCount);
   assert.deepEqual((await send({action:'research_view',selection})).research_view.report.publications,[publication]);
   wallClock.push({prepared_ms:prepared.prepared_ms,started,attempted,elapsed_ms:attempted-prepared.prepared_ms,error:failed.reply.error,unchanged_publications:true,resubmitted:false});
  }
  await click('预览人工发布');await check('确认人工研究发布');
  await rpc({control:'reopen'});session++;
  await click('确认发布研究版本');assert.match(host.textContent,/发布状态待核对/);
  const count=trace.filter(x=>x.request.action==='research_finish'&&x.request.publish).length;
  await rpc({control:'reopen'});session++;
  await click('读取研究报告');assert.match(host.textContent,/未找到本次正式版本/);
  assert.equal(trace.filter(x=>x.request.action==='research_finish'&&x.request.publish).length,count,'reconcile must not resubmit');
  assert.deepEqual((await send({action:'research_view',selection})).research_view.report.publications,[publication]);
  const beforePublished=trace.filter(x=>x.request.action==='research_finish'&&x.request.publish).length;
  await click('预览人工发布');await check('确认人工研究发布');await click('确认发布研究版本',true);
  assert.equal(trace.filter(x=>x.request.action==='research_finish'&&x.request.publish).length,beforePublished+1,'rapid duplicate clicks publish once');
  const finalView=(await send({action:'research_view',selection})).research_view;
  assert.equal(finalView.report.publications.length,2);assert.ok(finalView.report.publications.some(p=>p.frozen_candidate.id===pending.id));
  assert.deepEqual(finalView.report.publications.find(p=>p.id===publication.id),publication,'publishing a new candidate cannot rewrite old history');
  await act(async()=>root.render(null));await rpc({control:'reopen'});session++;
  await act(async()=>render(target,1));await settle();await click('读取此冻结研究版本');
  assert.match(host.querySelector('[aria-label="正文单条阅读"]').textContent,/Evidence remains a synthetic contract source/);
  await act(async()=>render({...target,publicationId:'e'.repeat(32)},2));await settle();await click('读取此冻结研究版本');
  assert.match(host.textContent,/指定冻结正式版本未找到或范围不符/);assert.ok(!host.querySelector('[aria-label="正文单条阅读"]'),'missing frozen id must not open another publication');
  mode='wrong-view';await act(async()=>render(target,3));await settle();await click('读取此冻结研究版本');assert.match(host.textContent,/研究读回范围不一致/);assert.ok(!host.querySelector('[aria-label="正文单条阅读"]'),'wrong company view must not become frozen reading');
  mode='';await act(async()=>render(target,4));await settle();await click('读取此冻结研究版本');assert.match(host.querySelector('[aria-label="正文单条阅读"]').textContent,/Evidence remains a synthetic contract source/);

  assert.equal(window.localStorage.length,0);assert.equal(window.sessionStorage.length,0);
 }finally{await act(async()=>root.unmount());host.remove();child.stdin.end();await exited;if(process.env.NANFENG_RESEARCH_TRANSCRIPT)await writeFile(process.env.NANFENG_RESEARCH_TRANSCRIPT,JSON.stringify({same_process_runtime_reopens:session,wallClock,injections,trace,stderr},null,2));}
});
