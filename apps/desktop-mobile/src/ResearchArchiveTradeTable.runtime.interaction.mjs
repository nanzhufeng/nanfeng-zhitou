import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {writeFile,readFile} from 'node:fs/promises';
import {File} from 'node:buffer';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node','DOMParser'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.innerWidth=412;globalThis.innerHeight=1000;globalThis.getComputedStyle=window.getComputedStyle.bind(window);
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchArchiveTradeTable}=await server.ssrLoadModule('/src/ResearchArchiveTradeTable.tsx');
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const binary=process.env.NANFENG_ARCHIVE_UI_RUNTIME;
test('production research panel and archive table use mobile Runtime/SQLCipher for DOCX, three stances, revision, exact receipts and offline reopen',{skip:!binary,timeout:60000},async()=>{
 const child=spawn(binary,['--ignored','--exact','mobile_identity::contract::research_contract::archive_table::archive_table_ui_driver','--nocapture'],{stdio:['pipe','pipe','pipe']});
 const pending=new Map(),transcript=[];let sequence=0,stderr='',readyResolve,readyReject;
 const ready=new Promise((resolve,reject)=>{readyResolve=resolve;readyReject=reject});
 const exit=new Promise(resolve=>child.once('exit',(code,signal)=>{const error=Error(`fixture exited ${code}/${signal}: ${stderr}`);readyReject(error);for(const p of pending.values())p.reject(error);pending.clear();resolve(code)}));
 child.stderr.on('data',data=>stderr+=data);
 const lines=createInterface({input:child.stdout});lines.on('line',line=>{const start=line.indexOf('ARCHIVE_UI ');if(start<0)return;const message=JSON.parse(line.slice(start+11));transcript.push(message);if(message.ready){readyResolve(message.ready);return}const p=pending.get(message.id);if(!p)return;pending.delete(message.id);if(message.error)p.reject(Error(JSON.stringify(message.error)));else p.resolve(message.result)});
 function call(payload){const id=++sequence;transcript.push({id,...payload});return new Promise((resolve,reject)=>{pending.set(id,{resolve,reject});child.stdin.write(JSON.stringify({id,...payload})+'\n')})}
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
 const button=t=>{const b=[...container.querySelectorAll('button')].find(b=>b.textContent===t);assert.ok(b,t);return b};
 const calls=[];let mode='normal',fileId,view,lastView;
 const request=async operation=>{
  calls.push(structuredClone(operation));
  const sent=structuredClone(operation);
  if(mode==='wrong-scope'&&sent.action==='archive_trade_table_confirm')sent.confirmation.scope.entity='e'.repeat(32);
  const result=await call({operation:sent});if(result.research_view)lastView=result.research_view;
  if(result.file)fileId??=result.file.id;
  if(mode==='lost-question'&&operation.action==='research_question_save')throw Error('test transport dropped the committed question reply');
  if(mode==='foreign-question'&&operation.action==='research_view')result.research_view.scope.entity='e'.repeat(32);
  if(mode==='lost'&&operation.action==='archive_trade_table_confirm')throw Error('test transport dropped the real committed reply');
  if(mode==='foreign-receipt'&&operation.action==='archive_trade_table_receipt')result.file.archive_table_confirmation.confirmed_by='f'.repeat(32);
  return result;
 };
 async function change(label,value){const input=container.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);await act(async()=>{const prototype=input instanceof window.HTMLSelectElement?window.HTMLSelectElement.prototype:input instanceof window.HTMLTextAreaElement?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(prototype,'value').set.call(input,value);input.dispatchEvent(new window.Event(input.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
  async function settle(){for(let i=0;i<200&&pending.size;i++)await act(async()=>await new Promise(resolve=>setTimeout(resolve,5)));assert.equal(pending.size,0);await act(async()=>{})}
 async function mount(){await act(async()=>root.render(null));await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view,request,disabled:false})));for(const [label,value] of [['表行原报告',view.facts[0].fact.id],['表行声明来源标识','synthetic-ui-source'],['表行模板名称','本人合成模板'],['表行模板版本','v1'],['表行原文行号','1']])await change(label,value);await act(async()=>button('解析并校验当前字段').click());await settle();assert.match(container.textContent,/SYNTABLE/);assert.equal(container.querySelectorAll('[aria-label^="核对行1 "]').length,13)}
 async function check(){const checks=[...container.querySelectorAll('[aria-label^="核对行1 "]')];for(const box of checks.slice(0,12))await act(async()=>box.click());assert.ok(button('保存已核对派生来源').disabled);await act(async()=>checks[12].click());assert.equal(button('保存已核对派生来源').disabled,false)}
 try{
  const native=await ready;view={scope:native.scope,facts:[{kind:'original',fact:native.original}],questions:[],report:{}};
  await mount();await check();
  await act(async()=>{button('保存本人列规则版本').click();button('保存本人列规则版本').click()});
  // act does not wait for the external process; drain the real request and React work.
  await settle();assert.equal(calls.filter(c=>c.action==='archive_mapping_template_save').length,1);
  await act(async()=>button('读取本人已保存模板').click());await settle();assert.match(container.textContent,/synthetic-ui-source · 本人合成模板 · v1/);
  mode='lost';await act(async()=>{button('保存已核对派生来源').click();button('保存已核对派生来源').click()});await settle();assert.equal(calls.filter(c=>c.action==='archive_trade_table_confirm').length,1);assert.ok(button('保存已核对派生来源').disabled);assert.ok(fileId);
  mode='foreign-receipt';await act(async()=>button('回读精确派生来源保存结果').click());await settle();assert.ok(button('保存已核对派生来源').disabled);assert.doesNotMatch(container.textContent,/已保存，尚未入账/);
  mode='normal';await act(async()=>button('回读精确派生来源保存结果').click());await settle();assert.match(container.textContent,/已保存，尚未入账/);assert.ok(container.textContent.includes(fileId));
  await call({control:'reopen'});await mount();await settle();await check();
  await act(async()=>button('保存已核对派生来源').click());await settle();assert.match(container.textContent,/已保存，尚未入账/);assert.equal(transcript.filter(x=>x.result?.file).every(x=>x.result.file.id===fileId),true);
  await mount();await settle();await check();mode='wrong-scope';await act(async()=>button('保存已核对派生来源').click());await settle();assert.ok(button('保存已核对派生来源').disabled);assert.doesNotMatch(container.textContent,/已保存，尚未入账/);
  await call({control:'reopen'});mode='normal';await act(async()=>button('回读精确派生来源保存结果').click());await settle();assert.match(container.textContent,/已保存，尚未入账/);
  // Same source/version, changed column-rule metadata is a real conflict.
  await mount();await settle();await change('表行模板名称','不同模板名称');await act(async()=>button('解析并校验当前字段').click());await settle();await act(async()=>button('保存本人列规则版本').click());await settle();assert.match(container.textContent,/勿重复保存/);assert.ok(button('保存本人列规则版本').disabled);
  await call({control:'reopen'});await act(async()=>button('读取本人已保存模板').click());await settle();assert.match(container.textContent,/已保存不同列规则/);assert.equal(container.querySelector('[aria-label="表行模板名称"]').value,'不同模板名称');assert.ok(button('保存本人列规则版本').disabled);
  // Normal production ResearchPanel controls with actual native responses.
  await act(async()=>root.render(null));
  await act(async()=>root.render(createElement(ResearchPanel,{readonly:false,securities:[native.security],request})));
  async function tick(){await settle();await act(async()=>await new Promise(resolve=>setTimeout(resolve,25)));await settle()}
  async function click(label){const b=[...container.querySelectorAll('button')].find(b=>b.textContent===label||b.getAttribute('aria-label')===label);assert.ok(b,label);assert.equal(b.disabled,false,label);await act(async()=>b.click());await tick()}
  async function until(predicate){for(let i=0;i<150;i++){if(predicate())return;await tick()}assert.ok(predicate(),'expected UI state did not settle: '+[...container.querySelectorAll('[role="status"],[role="alert"]')].map(e=>e.textContent).join(' | '))}
  async function source(label,id){await click(label);const option=document.querySelector(`[role="option"][value="${id}"]`);assert.ok(option,label+':'+id);await act(async()=>option.click());await tick()}
  async function authorize(){const box=[...container.querySelectorAll('label')].find(e=>e.textContent.includes('确认有本地存储展示权限'))?.querySelector('input');assert.ok(box);await act(async()=>box.click());await tick()}
  await change('研究证券',native.scope.entity);await tick();await click('新建研究');
  const docxBytes=await readFile('../../tests/fixtures/research-archive/reviewed-trade-table.docx');
  await change('原报告UTC发布时间','2026-11-01T01:30');
  const picker=container.querySelector('[aria-label="选择本地原报告文件"]');assert.ok(picker);Object.defineProperty(picker,'files',{value:[new File([docxBytes],'明确合成的交易报告.docx')],configurable:true});
  await act(async()=>picker.dispatchEvent(new Event('change',{bubbles:true})));await tick();await until(()=>!picker.closest('fieldset').disabled);
  await click('生成原报告待核对内容');await until(()=>container.querySelector('[aria-label="研究待保存内容"]')?.textContent.includes('段落 2'));
  assert.match(container.querySelector('[aria-label="研究待保存内容"]').textContent,/提取与校验信息/);assert.match(container.textContent,/段落 2/);
  await authorize();await click('保存研究事实');
  const original=calls.filter(c=>c.action==='research_save'&&c.fact.kind==='original').at(-1).fact.fact;
  assert.deepEqual(original.document,[...docxBytes]);assert.equal(original.archive_extraction.parser_version,'docx-main-paragraphs-v1');assert.ok(lastView.facts.some(r=>r.fact.id===original.id));
  for(const [label,value] of [['表行原报告',original.id],['表行声明来源标识','synthetic-docx-source'],['表行模板名称','合成DOCX列规则'],['表行模板版本','v1'],['表行原文行号','2']])await change(label,value);
  await click('解析并校验当前字段');assert.equal(container.querySelectorAll('[aria-label^="核对行2 "]').length,13);
  for(const box of container.querySelectorAll('[aria-label^="核对行2 "]'))await act(async()=>box.click());
  await click('保存已核对派生来源');assert.match(container.textContent,/已保存，尚未入账/);
  const docxFile=transcript.filter(x=>x.result?.file?.archive_table?.original_id===original.id).at(-1).result.file;
  assert.equal(docxFile.archive_table.parser_version,'docx-main-paragraphs-v1');assert.equal(docxFile.archive_table.original_sha256,original.document_sha256);
  const evidence=[];
  for(const stance of ['support','counter','neutral']){
   await source('证据原报告',original.id);const area=container.querySelector('[aria-label="证据只读原文"]');assert.ok(area);const ranges=[[0,10],[10,20],[21,45]],range=ranges[evidence.length];await act(async()=>{area.focus();area.setSelectionRange(...range);document.dispatchEvent(new Event('selectionchange',{bubbles:true}));area.dispatchEvent(new Event('mouseup',{bubbles:true}))});await tick();await change('证据定位说明','同一合成原件的不同片段 '+stance);await change('证据标题','合成证据 '+stance);await change('证据作者','合成核对者');await click('生成证据待核对内容');await authorize();await click('保存研究事实');
   const fact=calls.filter(c=>c.action==='research_save'&&c.fact.kind==='evidence').at(-1).fact.fact;evidence.push(fact);assert.equal(fact.original_report_id,original.id);assert.equal(fact.archive_text_reference.original_sha256,original.document_sha256);
  }
  for(const [label,value] of [['候选研究标题','合成研究完整证据链'],['候选研究时间范围','未来一年'],['候选研究正文','明确合成的核对记录，不是投资建议'],...['价值驱动','关键假设','风险','失效条件','催化剂','监控指标'].map(v=>['候选'+v,'合成'+v])])await change(label,value);
  for(let i=0;i<evidence.length;i++)await change('候选证据立场 '+evidence[i].id,['support','counter','neutral'][i]);
  await click('生成研究候选待核对内容');await until(()=>container.querySelector('[aria-label="研究待保存内容"]')?.textContent.includes('合成研究完整证据链'));
  const review=container.querySelector('[aria-label="研究待保存内容"]').textContent;for(const stance of ['支持','反证','中性'])assert.ok(review.includes(stance));
  await authorize();await click('保存研究事实');await change('研究理由','逐份原件、支持反证及中性均已核对，仅作合成验收');await click('预览人工发布');
  const publicationPreview=container.querySelector('[aria-label="研究发布预览"]');assert.ok(publicationPreview);for(const stance of ['支持','反证','中性'])assert.ok(publicationPreview.textContent.includes(stance));
  const publishBox=container.querySelector('[aria-label="确认人工研究发布"]');await act(async()=>publishBox.click());await click('确认发布研究版本');
  const publication=structuredClone(lastView.report.latest_publication);assert.ok(publication);assert.equal(publication.frozen_candidate.evidence.length,3);assert.deepEqual(publication.frozen_candidate.evidence.map(e=>e.stance).sort(),['counter','neutral','support']);
  await source('被纠错证据',evidence[0].id);await source('证据原报告',original.id);await click('采用原报告全文');await change('证据标题','合成支持证据纠错版本');await change('证据作者','合成核对者');await click('生成证据待核对内容');await authorize();await click('保存研究事实');
  const correction=calls.filter(c=>c.action==='research_save'&&c.fact.kind==='evidence').at(-1).fact.fact;
  assert.equal(correction.supersedes,evidence[0].id);assert.ok(lastView.report.pending_evidence_ids.includes(correction.id));assert.deepEqual(lastView.report.latest_publication,publication);assert.deepEqual(lastView.facts.find(r=>r.fact.id===evidence[0].id).fact,evidence[0]);assert.match(container.textContent,/待重评/);
  // Explicit replacement requires a newly reviewed candidate and publication.
  for(const [label,value] of [['候选研究标题','合成研究纠错后第二版'],['候选研究时间范围','未来一年'],['候选研究正文','本人重新审阅纠错证据后形成的新版本'],...['价值驱动','关键假设','风险','失效条件','催化剂','监控指标'].map(v=>['候选'+v,'重新核对'+v])])await change(label,value);
  for(const [fact,stance] of [[correction,'support'],[evidence[1],'counter'],[evidence[2],'neutral']])await change('候选证据立场 '+fact.id,stance);
  await click('生成研究候选待核对内容');await authorize();await click('保存研究事实');await change('研究理由','明确采用纠错证据的新版本，保留第一版');await click('预览人工发布');await click('取消研究发布');assert.equal(container.querySelector('[aria-label="研究发布预览"]'),null);assert.deepEqual(lastView.report.latest_publication,publication);await click('预览人工发布');
  await act(async()=>container.querySelector('[aria-label="确认人工研究发布"]').click());await click('确认发布研究版本');
  const secondPublication=structuredClone(lastView.report.latest_publication);assert.equal(secondPublication.version,2);assert.deepEqual(lastView.report.publications.find(p=>p.id===publication.id),publication);assert.ok(secondPublication.frozen_candidate.evidence.some(e=>e.anchor.evidence_id===correction.id));assert.equal(secondPublication.frozen_candidate.evidence.some(e=>e.anchor.evidence_id===evidence[0].id),false);assert.equal(lastView.report.pending_evidence_ids.includes(correction.id),false);
  await change('研究问题正文','合成问题：纠错后的原件还缺什么？');await change('研究问题来源',correction.id);await act(async()=>container.querySelector('[aria-label="确认保存研究问题"]').click());
  const questionWritesBefore=calls.filter(c=>c.action==='research_question_save').length;
  await act(async()=>{button('保存研究问题').click();button('保存研究问题').click()});await tick();
  assert.equal(calls.filter(c=>c.action==='research_question_save').length-questionWritesBefore,1,'one question click burst must create only one question');
  assert.equal(lastView.questions.filter(q=>q.body==='合成问题：纠错后的原件还缺什么？').length,1);assert.equal(lastView.questions.at(-1).source_fact_id,correction.id);
  await change('研究问题正文','合成问题：保存回执丢失后核对同一条');await change('研究问题来源',original.id);await act(async()=>container.querySelector('[aria-label="确认保存研究问题"]').click());
  mode='lost-question';await click('保存研究问题');const questionWrites=calls.filter(c=>c.action==='research_question_save').length;assert.ok(button('保存研究问题').disabled);
  mode='foreign-question';await click('核对保存状态');assert.ok(button('保存研究问题').disabled);assert.equal(container.querySelector('[aria-label="研究问题正文"]').value,'合成问题：保存回执丢失后核对同一条');
  mode='normal';await click('核对保存状态');assert.equal(calls.filter(c=>c.action==='research_question_save').length,questionWrites);assert.equal(container.querySelector('[aria-label="研究问题正文"]').value,'');assert.equal(lastView.questions.length,2);
  const selection=calls.filter(c=>c.action==='research_view').at(-1).selection;
  await call({control:'reopen'});const reopened=await call({operation:{action:'research_view',selection}});
  assert.equal(reopened.research_view.questions.length,2);assert.deepEqual(reopened.research_view.report.latest_publication,secondPublication);assert.deepEqual(reopened.research_view.report.publications.find(p=>p.id===publication.id),publication);assert.equal(reopened.research_view.report.pending_evidence_ids.includes(correction.id),false);assert.deepEqual(reopened.research_view.facts.find(r=>r.fact.id===original.id).fact,original);
  const savedQuestion=calls.filter(c=>c.action==='research_question_save').at(-1).draft;
  for(const fault of ['authorization','owner','entity','source']){
   const draft=structuredClone(savedQuestion);draft.id=crypto.randomUUID().replaceAll('-','');
   if(fault==='owner')draft.scope.owner='f'.repeat(32);if(fault==='entity')draft.scope.entity='e'.repeat(32);if(fault==='source')draft.source_fact_id='9'.repeat(32);
   await assert.rejects(()=>call({operation:{action:'research_question_save',draft,authorized:fault!=='authorization'}}));await call({control:'reopen'});
  }
  const afterRejected=await call({operation:{action:'research_view',selection}});assert.equal(afterRejected.research_view.questions.length,2);
  const accounts=await call({operation:{action:'accounts'}}),receipt=await call({operation:{action:'file_receipt',file_id:fileId}});assert.deepEqual(accounts.accounts,[]);assert.equal(receipt.receipt,null);assert.equal(calls.some(c=>c.action==='file_confirm'),false);
 }finally{await act(async()=>root.unmount());container.remove();child.stdin.end();const timeout=setTimeout(()=>child.kill('SIGTERM'),3000);await exit;clearTimeout(timeout);lines.close();if(process.env.NANFENG_ARCHIVE_UI_TRANSCRIPT)await writeFile(process.env.NANFENG_ARCHIVE_UI_TRANSCRIPT,JSON.stringify({identity:'synthetic',credentials:'test Keys repository',storage:'actual SQLCipher',transcript,stderr},null,2))}
});
