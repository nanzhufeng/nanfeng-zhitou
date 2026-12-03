import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {createHash} from 'node:crypto';
import {writeFile} from 'node:fs/promises';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node','DOMParser'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.innerWidth=1280;globalThis.innerHeight=1000;globalThis.getComputedStyle=window.getComputedStyle.bind(window);
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearchDraftContext,ordinaryResearchDraftClient}=await server.ssrLoadModule('/src/OrdinaryResearchDraft.ts');
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const binary=process.env.NANFENG_ORDINARY_UI_RUNTIME;
test('research preview and comparison respect current reviewed inputs through ordinary Runtime',{skip:!binary,timeout:60000},async()=>{
 const child=spawn(binary,['--rpc'],{stdio:['pipe','pipe','pipe']});
 const queue=[],waiters=[],trace=[];let stderr='',serial=Promise.resolve(),outstanding=0;
 child.stderr.on('data',v=>stderr+=v);const exited=new Promise(resolve=>child.once('exit',resolve));
 createInterface({input:child.stdout}).on('line',line=>{const v=JSON.parse(line);if(waiters.length)waiters.shift()(v);else queue.push(v)});
 const next=()=>queue.length?Promise.resolve(queue.shift()):new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(Error('RPC timeout '+stderr)),15000);waiters.push(v=>{clearTimeout(timer);resolve(v)})});
 const rpc=request=>{outstanding++;const task=serial.then(async()=>{child.stdin.write(JSON.stringify(request)+'\n');const reply=await next();trace.push({request,reply});if(reply.error)throw Error(reply.error);return reply.result}).finally(()=>outstanding--);serial=task.catch(()=>{});return task};
 const security={id:'US:SYNJOURNAL:USD:stock',symbol:'SYNJOURNAL',name:'隔离日志样本',venue:'US',currency:'USD',kind:'stock'};
 const send=operation=>rpc({namespace:'guest',security,operation});
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);
 let mode='';
 const request=async operation=>{
  if(mode==='cancel-failure'&&operation.action==='research_finish'&&!operation.publish)throw Error('Synthetic cancel transport unavailable');
  const r=await send(operation);
  if(mode.startsWith('compare-')&&operation.action==='research_compare'){const c=r.research_comparison.right.frozen_candidate;const field=mode.slice(8);if(['owner','catalog','entity'].includes(field))c.scope[field]='f'.repeat(32);else c[field]='alien';}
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
  assert.equal((await next()).ready,true);
  mapped=(await send({action:'accounts'})).securities[0];
  const selection={catalog:mapped.catalog,entity:mapped.instrument,thesis_id:'6'.repeat(32),branch:'main'};
  const scope=(await send({action:'research_view',selection})).research_view.scope;
  const document=Array.from(Buffer.from('Synthetic revenue grew; cash conversion remains uncertain.'));
  const original={id:'7'.repeat(32),scope,canonical_source:{archive:'合成报告：收入与现金'},published_ms:1,collected_ms:2,document_sha256:createHash('sha256').update(Buffer.from(document)).digest('hex'),document};
  const evidence={id:'8'.repeat(32),scope,kind:'public_fact',title:'合成收入证据',original_report_id:original.id,source:original.canonical_source,document,document_sha256:original.document_sha256,locator:{byte_start:0,byte_end:document.length,label:'完整合成段落'},published_ms:1,collected_ms:3,applicable_from_ms:1,applicable_to_ms:null,author:'Synthetic human',extraction:'manual',model:null,supersedes:null};
  for(const [kind,fact] of [['original',original],['evidence',evidence]])await send({action:'research_save',fact:{kind,fact},authorized:true});
  const view=(await send({action:'research_view',selection})).research_view;
  const candidate={id:'9'.repeat(32),scope,thesis_id:selection.thesis_id,branch:'main',base_publication:null,title:'合成研究第一版',body:'收入增长仍需用现金回收检验。',time_horizon:'year',value_drivers:['收入'],assumptions:['现金回收稳定'],risks:['回收放缓'],invalidation_conditions:['应收增加'],catalysts:['下季报告'],monitoring_metrics:['经营现金流'],evidence:[{anchor:{evidence_id:evidence.id,fingerprint:view.evidence_fingerprints[evidence.id]},stance:'support'}],author:{kind:'human',user_id:scope.owner},created_ms:4};
  await send({action:'research_save',fact:{kind:'candidate',fact:candidate},authorized:true});
  const rp=(await send({action:'research_prepare',candidate_id:candidate.id,reason:'本人核对合成原文'})).research_preview;
  const publication=(await send({action:'research_finish',token:rp.token,publish:true,confirmed:true})).research_publication;
  async function publish(c){await send({action:'research_save',fact:{kind:'candidate',fact:c},authorized:true});const p=(await send({action:'research_prepare',candidate_id:c.id,reason:'核对合成分支'})).research_preview;return (await send({action:'research_finish',token:p.token,publish:true,confirmed:true})).research_publication}
  await publish({...candidate,id:'b'.repeat(32),branch:'bear',title:'独立风险分支',body:'回款放缓风险',created_ms:Date.now()});
  const pending={...candidate,id:'c'.repeat(32),base_publication:publication.id,title:'下一版候选',body:'新增未决风险',created_ms:Date.now()};
  await send({action:'research_save',fact:{kind:'candidate',fact:pending},authorized:true});
  const target={catalog:scope.catalog,entity:scope.entity,thesisId:selection.thesis_id,branch:'main',publicationId:publication.id};
  const client=ordinaryResearchDraftClient('guest');
  const render=(targetOverride=target,revision=1)=>root.render(h(OrdinaryResearchDraftContext.Provider,{value:client},h(ResearchPanel,{storageKind:'ordinary',readonly:false,securities:[mapped],request,frozenResearchRequest:{target:targetOverride,revision}})));
  await act(async()=>render());await settle();await click('读取此冻结研究版本');await click('按需编辑');
  const result=()=>host.querySelector('[aria-label="研究分支比较结果"]');
  const preview=()=>host.querySelector('[aria-label="研究发布预览"]');
  await change('左研究分支','main');await change('右研究分支','bear');await click('比较两个冻结分支');assert.ok(result());
  await change('右研究分支','missing');assert.ok(result()===null,'changed branch input must invalidate old comparison');
  await click('比较两个冻结分支');assert.ok(result()===null,'failed comparison must not display a prior result');
  await change('右研究分支','bear');for(const field of ['owner','catalog','entity','thesis_id','branch']){mode='compare-'+field;await click('比较两个冻结分支');assert.ok(result()===null,'wrong '+field+' comparison must be rejected');}
  mode='';await click('比较两个冻结分支');assert.ok(result());
  await change('研究理由','初次理由');for(const field of ['owner','catalog','entity','thesis_id','branch','id','body','reason']){mode='preview-'+field;await click('预览人工发布');assert.ok(preview()===null,'wrong '+field+' preview must be rejected before review');}
  mode='';await click('预览人工发布');assert.ok(preview());await check('确认人工研究发布');
  await change('研究理由','修订后的理由');assert.ok(preview()===null,'editing reason must invalidate old preview and consent');
  await click('预览人工发布');assert.equal(host.querySelector('[aria-label="确认人工研究发布"]').checked,false);assert.match(preview().textContent,/修订后的理由/);
  mode='cancel-failure';await click('取消研究发布');assert.ok(preview(),'failed ordinary cancel retains original preview');assert.equal(host.querySelector('[aria-label="确认人工研究发布"]').checked,false);
  mode='';await click('取消研究发布');assert.ok(preview()===null);
  assert.equal((await send({action:'research_view',selection})).research_view.report.publications.length,1);
  await click('预览人工发布');await check('确认人工研究发布');
  await rpc({control:'reopen'});
  await click('确认发布研究版本');assert.match(host.textContent,/发布状态待核对/);
  const count=trace.filter(x=>x.request.operation?.action==='research_finish'&&x.request.operation.publish).length;
  await click('读取研究报告');assert.match(host.textContent,/未找到本次正式版本/);
  assert.equal(trace.filter(x=>x.request.operation?.action==='research_finish'&&x.request.operation.publish).length,count,'reconcile must not resubmit');
  assert.deepEqual((await send({action:'research_view',selection})).research_view.report.publications,[publication]);
  await change('候选研究标题','保留的候选草稿');await change('候选研究正文','尚未保存的本人判断');
  await change('已有研究',`${selection.thesis_id}:bear`);await click('保留草稿并读取');
  await change('已有研究',`${selection.thesis_id}:main`);await click('按需编辑');
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'保留的候选草稿');
  await change('已有研究',`${selection.thesis_id}:bear`);await click('丢弃研究草稿并读取');
  await change('已有研究',`${selection.thesis_id}:main`);await click('按需编辑');
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'');
  await act(async()=>root.render(null));await act(async()=>render());await settle();await click('读取此冻结研究版本');await click('按需编辑');
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'','discarded candidate must not revive after remount');
  assert.deepEqual((await send({action:'research_view',selection})).research_view.report.publications,[publication]);

  await act(async()=>render({...target,publicationId:'e'.repeat(32)},2));await settle();await click('读取此冻结研究版本');
  assert.match(host.textContent,/指定冻结正式版本未找到或范围不符/);assert.ok(!host.querySelector('[aria-label="正文单条阅读"]'),'missing frozen id must not open another publication');
  mode='wrong-view';await act(async()=>render(target,3));await settle();await click('读取此冻结研究版本');assert.match(host.textContent,/研究读回范围不一致/);assert.ok(!host.querySelector('[aria-label="正文单条阅读"]'),'wrong company view must not become frozen reading');
  mode='';await act(async()=>render(target,4));await settle();await click('读取此冻结研究版本');assert.match(host.querySelector('[aria-label="正文单条阅读"]').textContent,/收入增长仍需用现金回收检验/);

  await click('按需编辑');await change('研究理由','再次核对原候选');await click('预览人工发布');await check('确认人工研究发布');
  const before=trace.filter(x=>x.request.operation?.action==='research_finish'&&x.request.operation.publish).length;
  await click('确认发布研究版本',true);
  assert.equal(trace.filter(x=>x.request.operation?.action==='research_finish'&&x.request.operation.publish).length,before+1,'same-turn duplicate confirmation sends exactly once');
  const after=(await send({action:'research_view',selection})).research_view.report.publications;
  assert.equal(after.length,2);assert.deepEqual(after.find(p=>p.id===publication.id),publication);

 }finally{await act(async()=>root.unmount());host.remove();child.stdin.end();await exited;if(process.env.NANFENG_RESEARCH_TRANSCRIPT)await writeFile(process.env.NANFENG_RESEARCH_TRANSCRIPT,JSON.stringify({trace,stderr},null,2));}
});
