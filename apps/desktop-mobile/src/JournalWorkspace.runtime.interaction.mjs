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
const {createElement:h,act,useState}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {JournalPageWorkspace}=await server.ssrLoadModule('/src/JournalPageWorkspace.tsx');
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const binary=process.env.NANFENG_ORDINARY_UI_RUNTIME;
test('production journal workspace persists exact research, decision revisions, review answers and actions through ordinary Runtime',{skip:!binary,timeout:60000},async()=>{
 const child=spawn(binary,['--rpc'],{stdio:['pipe','pipe','pipe']});
 const queue=[],waiters=[],trace=[];let stderr='',serial=Promise.resolve(),outstanding=0;
 child.stderr.on('data',v=>stderr+=v);const exited=new Promise(resolve=>child.once('exit',resolve));
 createInterface({input:child.stdout}).on('line',line=>{const v=JSON.parse(line);if(waiters.length)waiters.shift()(v);else queue.push(v)});
 const next=()=>queue.length?Promise.resolve(queue.shift()):new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(Error('RPC timeout '+stderr)),15000);waiters.push(v=>{clearTimeout(timer);resolve(v)})});
 const rpc=request=>{outstanding++;const task=serial.then(async()=>{child.stdin.write(JSON.stringify(request)+'\n');const reply=await next();trace.push({request,reply});if(reply.error)throw Error(reply.error);return reply.result}).finally(()=>outstanding--);serial=task.catch(()=>{});return task};
 const security={id:'US:SYNJOURNAL:USD:stock',symbol:'SYNJOURNAL',name:'隔离日志样本',venue:'US',currency:'USD',kind:'stock'};
 const send=operation=>rpc({namespace:'guest',security,operation});
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);
 let mode='',decisionWrites=0,reviewWrites=0;
 const request=async operation=>{
  if(operation.action==='typed_decision_finish'&&operation.publish)decisionWrites++;
  if(operation.action==='ordinary_review_finish'&&operation.publish)reviewWrites++;
  const r=await send(operation);
  if(mode==='lost-decision'&&operation.action==='typed_decision_finish'&&operation.publish)throw Error('test transport dropped committed decision reply');
  if(mode==='lost-review'&&operation.action==='ordinary_review_finish'&&operation.publish)throw Error('test transport dropped committed review reply');
  if(mode==='wrong-decision'&&operation.action==='typed_decision_view'&&r.typed_decision_view.decisions.length)r.typed_decision_view.decisions.at(-1).draft.body.reason='wrong readback';
  if(mode==='wrong-review'&&operation.action==='ordinary_review_view'&&r.ordinary_review_view.history.length)r.ordinary_review_view.history.at(-1).draft.body.observed_result='wrong readback';
  return r;
 };
 const visible=e=>!e.closest('[hidden]');
 const button=text=>{const e=[...host.querySelectorAll('button')].find(e=>visible(e)&&(e.textContent.trim()===text||e.getAttribute('aria-label')===text));assert.ok(e,`${text}; status: ${[...host.querySelectorAll('[role="status"],[role="alert"]')].map(e=>e.textContent).join(' | ')}`);assert.equal(e.disabled,false,text);return e};
 async function settle(){for(let i=0;i<500;i++){await act(async()=>await new Promise(r=>setTimeout(r,2)));if(!outstanding){await act(async()=>{});if(!outstanding)return}}throw Error('UI did not settle')}
 async function click(text,burst=false){const e=button(text);await act(async()=>{e.click();if(burst)e.click()});await settle()}
 async function change(label,value){const e=[...host.querySelectorAll(`[aria-label="${label}"]`)].find(visible);assert.ok(e,label);assert.ok(!e.closest('fieldset')?.disabled,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))});await settle()}
 async function check(label){const e=[...host.querySelectorAll(`[aria-label="${label}"]`)].find(visible);assert.ok(e,label);await act(async()=>e.click());await settle()}
 let mapped,frozenTarget;
 function App(){const [reviewSeed,setReviewSeed]=useState(null);return h(JournalPageWorkspace,{active:true,heading:h('h1',null,'日志与会议'),readonly:false,securities:[mapped],request,reviewSeed,onOpenResearch:target=>{frozenTarget=target},onStartReview:id=>setReviewSeed({decisionId:id,revision:Date.now()}),onChooseSecurity:()=>{throw Error('unexpected choose security')}})}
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
  await act(async()=>root.render(h(App)));await settle();
  await click('记录日志');await change('决定证券',mapped.instrument);await change('类型化日志阶段','plan');await change('投资动作','watch');
  for(const [label,value] of [['决定标题','现金回收待验证的观察计划'],['决定理由','收入增长尚不能证明现金回收改善。'],['核心假设','下一季回款保持稳定'],['最大风险','应收增长'],['逻辑失效条件','现金流持续低于利润'],['替代方案','继续观察'],['机会成本','暂不配置'],['未来验证指标','下季经营现金流'],['本版决定记录原因','先记录观察依据'],['计划量值缺失或不适用说明','观察计划无交易价格和数量']])await change(label,value);
  await change('决定验证日期','2030-01-02');await click('读取决定引用资料');await check(`决定引用研究 ${publication.id}`);
  await click('预览投资日志');await click('取消决定预览');
  assert.equal((await send({action:'typed_decision_view'})).typed_decision_view.decisions.length,0);
  await click('预览投资日志');await check('确认投资日志');mode='lost-decision';await click('确认保存投资决定',true);
  assert.equal(decisionWrites,1);assert.equal(host.querySelector('[aria-label="决定标题"]').value,'现金回收待验证的观察计划');
  mode='wrong-decision';await click('核对决定保存状态');assert.equal(host.querySelector('[aria-label="决定标题"]').value,'现金回收待验证的观察计划');
  mode='';await click('核对决定保存状态');assert.equal(decisionWrites,1);
  const first=(await send({action:'typed_decision_view'})).typed_decision_view.decisions[0];
  assert.deepEqual(first.draft.research_ids,[publication.id]);assert.equal(first.sources.financial,null);assert.equal(first.sources.research[0].fact.id,publication.id);
  await click('基于此版修订决定');await change('决定标题','新增风险后的观察计划');await change('本版决定记录原因','现金回收仍待报告核对');
  await click('预览投资日志');await check('确认投资日志');await click('确认保存投资决定');
  const history=(await send({action:'typed_decision_view'})).typed_decision_view.decisions;
  assert.equal(history.length,2);assert.deepEqual(history.find(d=>d.id===first.id),first);const second=history.find(d=>d.id!==first.id);assert.equal(second.version,2);assert.equal(second.root,first.root);
  await click(`以此${second.draft.body.stage==='plan'?'计划':'决定'}开始复盘`);await click('读取原决定');await click('引用原决定开始复盘');
  for(const [label,value] of [['复盘标题','下季现金回收核对'],['原判断核对','收入增长并不自动带来现金改善。'],['观察到的结果','合成报告显示收入增长；尚缺下一季现金数据。'],['纪律与风险','未因收入变化直接买入'],['替代解释','季节性应收变化'],['资料缺口','下季现金流尚未发布'],['本版复盘原因','保留原判断并记录待办'],['行动内容','核对下一季经营现金流']])await change(label,value);
  await change('行动目标时间','2030-01-02T00:00');await click('预览公共复盘');await click('取消公共复盘预览');
  assert.equal((await send({action:'ordinary_review_view'})).ordinary_review_view.history.length,0);
  await click('预览公共复盘');await check('确认公共复盘');mode='lost-review';await click('确认保存公共复盘',true);assert.equal(reviewWrites,1,'one review confirmation dispatches once');
  mode='wrong-review';await click('核对公共复盘保存状态');assert.ok(host.textContent.includes('公共复盘回执与预览不一致'));
  mode='';await click('核对公共复盘保存状态');const review1=(await send({action:'ordinary_review_view'})).ordinary_review_view.history[0];
  assert.equal(review1.draft.body.actions[0].state,'planned');assert.deepEqual(review1.sources.decisions[0],second);
  await click('修订此公共复盘');await change('行动状态 1','completed');await change('行动结果 1','已核对合成报告，现金回收结论仍保留缺口');await change('本版复盘原因','补记行动完成结果');
  await click('预览公共复盘');await check('确认公共复盘');await click('确认保存公共复盘');
  const reviews=(await send({action:'ordinary_review_view'})).ordinary_review_view.history;
  assert.equal(reviews.length,2);assert.deepEqual(reviews.find(r=>r.id===review1.id),review1);const review2=reviews.find(r=>r.id!==review1.id);assert.equal(review2.version,2);assert.equal(review2.draft.body.actions[0].state,'completed');assert.equal(review2.draft.body.actions[0].id,review1.draft.body.actions[0].id);
  await rpc({control:'reopen'});assert.deepEqual((await send({action:'typed_decision_view'})).typed_decision_view.decisions,history);assert.deepEqual((await send({action:'ordinary_review_view'})).ordinary_review_view.history,reviews);
  await act(async()=>root.render(null));await act(async()=>root.render(h(App)));await click('读取记录');assert.ok(button('查看新增风险后的观察计划'));assert.ok(button('查看下季现金回收核对'));
  assert.equal(decisionWrites,2);assert.equal(reviewWrites,2);
  await click('查看新增风险后的观察计划');await click('在公司研究打开此正式版本');assert.equal(frozenTarget.publicationId,publication.id);
  // Simulate later, independently confirmed research. The original journal must
  // still open the exact publication it froze, even after newer versions exist.
  const later={...candidate,id:'b'.repeat(32),base_publication:publication.id,title:'合成研究第二版',body:'新报告后的研究正文',created_ms:Date.now()};
  async function publish(c){await send({action:'research_save',fact:{kind:'candidate',fact:c},authorized:true});const p=(await send({action:'research_prepare',candidate_id:c.id,reason:'本人核对后续合成研究'})).research_preview;return (await send({action:'research_finish',token:p.token,publish:true,confirmed:true})).research_publication}
  const latest=await publish(later);
  const bear=await publish({...candidate,id:'c'.repeat(32),branch:'bear',title:'现金回收风险分支',body:'回收放缓的独立假设',assumptions:['回收继续放缓'],created_ms:Date.now()});
  await send({action:'research_save',fact:{kind:'candidate',fact:{...later,id:'d'.repeat(32),base_publication:latest.id,title:'尚未确认的第三版',created_ms:Date.now()}},authorized:true});
  assert.deepEqual((await send({action:'typed_decision_view'})).typed_decision_view.decisions,history);
  await act(async()=>root.render(h(ResearchPanel,{storageKind:'ordinary',readonly:false,securities:[mapped],request,frozenResearchRequest:{target:frozenTarget,revision:1}})));await settle();await click('读取此冻结研究版本');
  const frozenReading=host.querySelector('[aria-label="正文单条阅读"]');assert.ok(frozenReading);assert.ok(frozenReading.textContent.includes('收入增长仍需用现金回收检验。'));assert.ok(!frozenReading.textContent.includes('新报告后的研究正文'),'the opened body must be the journal frozen version, not the latest publication');
  await click('按需编辑');await change('左研究分支','main');await change('右研究分支','bear');await click('比较两个冻结分支');
  const comparison=trace.filter(x=>x.request.operation?.action==='research_compare').at(-1).reply.result.research_comparison;
  assert.equal(comparison.left.id,latest.id);assert.equal(comparison.right.id,bear.id);assert.equal(comparison.differences.body_changed,true);assert.ok(host.textContent.includes('回收继续放缓'));
  await change('研究理由','只检查预览，暂不发布');await click('预览人工发布');const previewText=host.querySelector('[aria-label="研究发布预览"]').textContent;
  await change('右研究分支','not-published');await click('比较两个冻结分支');assert.equal(host.querySelector('[aria-label="研究发布预览"]').textContent,previewText,'failed comparison must preserve the independent publication preview');
  await click('取消研究发布');assert.equal(host.querySelector('[aria-label="研究发布预览"]'),null);
  const final=(await send({action:'research_view',selection})).research_view;assert.equal(final.report.publications.length,2);assert.equal(final.report.latest_publication.id,latest.id);assert.deepEqual(final.report.publications.find(p=>p.id===publication.id),publication);
 }finally{await act(async()=>root.unmount());host.remove();child.stdin.end();await exited;if(process.env.NANFENG_JOURNAL_TRANSCRIPT)await writeFile(process.env.NANFENG_JOURNAL_TRANSCRIPT,JSON.stringify({trace,stderr,decisionWrites,reviewWrites},null,2));}
});
