import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {OrdinaryReviewPanel}=await server.ssrLoadModule('/src/OrdinaryReviewPanel.tsx');
const {JournalPageWorkspace}=await server.ssrLoadModule('/src/JournalPageWorkspace.tsx');
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
const {JournalDraftContext}=await server.ssrLoadModule('/src/JournalDraftState.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
function visible(e){if(e.closest('[hidden]'))return false;for(let p=e.parentElement;p;p=p.parentElement)if(p.tagName==='DETAILS'&&!p.open&&!p.querySelector('summary')?.contains(e))return false;return true;}
async function click(host,text){const b=[...host.querySelectorAll('button')].find(b=>visible(b)&&b.textContent.replaceAll('›','').trim()===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,5))})}
async function change(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const p=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(p,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
test('public review freezes the selected decision; lost save and incorrect cancellation preserve draft until exact readback',async()=>{
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);let preview,saved,state,cancelWrong=true;const calls=[];
 const original=fixture.reopened.typed_decision_view.decisions[0];
 const request=async o=>{
  calls.push(o.action);
  if(o.action==='typed_decision_view')return fixture.reopened;
  if(o.action==='ordinary_review_view')return {ordinary_review_view:{history:saved?[saved]:[]}};
  if(o.action==='ordinary_review_prepare'){
   assert.equal(o.draft.instrument,original.draft.instrument);assert.deepEqual(o.draft.decision_ids,[original.id]);
   preview={token:'a'.repeat(32),owner:original.sources.ordinary.scope.owner,prepared_ms:Date.now(),draft:structuredClone(o.draft),sources:{scope:original.sources.ordinary.scope,security:original.sources.ordinary.security,known_ms:Date.now(),decisions:[original],period:null}};return {ordinary_review_preview:preview};
  }
  if(o.action==='ordinary_review_finish'){
   if(!o.publish)return {ordinary_review_cancelled_token:cancelWrong?'wrong':o.token};
   assert.equal(o.confirmed,true);saved={id:'b'.repeat(32),owner:preview.owner,author:'human',created_ms:preview.prepared_ms+1,root:'b'.repeat(32),version:1,preview_token:preview.token,draft:preview.draft,sources:preview.sources};throw Error('isolated lost receipt');
  }
  throw Error('unexpected action '+o.action);
 };
 try{
  await act(async()=>root.render(h(JournalDraftContext.Provider,{value:(_id,s)=>{state=s}},h(JournalPageWorkspace,{active:true,heading:h('header',{className:'confirmed-research-heading'},h('h1',null,'研究')),readonly:false,securities:fixture.boot.securities,request,reviewSeed:{decisionId:original.id,revision:1},onStartReview(){},onChooseSecurity(){}}))));
  await click(host,'读取原决定');await click(host,'引用原决定开始复盘');
  for(const label of ['复盘标题','原判断核对','观察到的结果','纪律与风险','替代解释','资料缺口','本版复盘原因','行动内容'])await change(host,label,label+'：仅隔离公共资料');
  await change(host,'行动目标时间','2030-01-01T00:00');
  const prepare=[...host.querySelectorAll('button')].find(e=>visible(e)&&e.textContent==='预览公共复盘');prepare.focus();host.scrollTop=196;
  await click(host,'预览公共复盘');assert.ok(host.querySelector('[aria-label="公共复盘预览"]'));assert.equal(host.scrollTop,0);assert.equal(visible(host.querySelector('.review-editor')),false);
  await click(host,'取消公共复盘预览');assert.ok(host.querySelector('[aria-label="公共复盘预览"]'),'wrong cancellation must preserve preview');
  cancelWrong=false;await click(host,'取消公共复盘预览');assert.equal(host.querySelector('[aria-label="公共复盘预览"]'),null);assert.equal(host.scrollTop,196);assert.equal(document.activeElement===prepare,true);
  await click(host,'预览公共复盘');await act(async()=>host.querySelector('[aria-label="确认公共复盘"]').click());await click(host,'确认保存公共复盘');
  assert.equal(state.uncertain,true);assert.equal(visible(host.querySelector('.review-editor')),false,'unknown save stays in its protected preview');assert.equal(host.querySelector('[aria-label="复盘标题"]').value,'复盘标题：仅隔离公共资料');
  await click(host,'核对公共复盘保存状态');assert.equal(state.uncertain,false);assert.equal(state.dirty,false);assert.equal(host.scrollTop,0,'successful exact readback opens the saved reader instead of restoring the editor');assert.equal(visible(host.querySelector('.review-editor')),false);assert.equal(visible(host.querySelector(`[data-journal-record="${saved.id}"]`)),true);
  assert.ok(host.textContent.includes(original.draft.body.title));assert.ok(host.querySelector('[aria-label="公共复盘历史"]'));
  assert.equal(calls.filter(a=>a==='ordinary_review_finish').length,3,'no automatic retry after lost save');
  assert.equal(calls.some(a=>a==='finance'||a==='investment_review_prepare'||a==='meeting_archive_prepare'),false);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('normal ordinary journal wires the original decision review entry to the public panel without private IPC',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const original=fixture.reopened.typed_decision_view.decisions[0],security=original.sources.ordinary.security;const calls=[];
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');calls.push(args.request.operation.action);
  const action=args.request.operation.action;
  if(action==='accounts')return args.request.security?fixture.boot:{ordinary_securities:[security]};
  if(action==='typed_decision_view')return fixture.reopened;
  if(action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};
  throw Error('unexpected public action '+action);
 }};
 try{
  await act(async()=>{root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange(){},onWatchlist(){},mode:'journal'}));await new Promise(r=>setTimeout(r,30))});
  await click(host,'读取记录');const row=[...host.querySelectorAll('.journal-index-row')].find(e=>visible(e)&&e.textContent.includes(original.draft.body.title));assert.ok(row);await act(async()=>{row.focus();row.click();await new Promise(r=>setTimeout(r,30))});await click(host,'以此决定开始复盘');
  const panel=host.querySelector('[aria-label="公共复盘与会议"]');assert.ok(panel);
  await click(panel,'读取原决定');assert.equal(panel.querySelector('[aria-label="公共复盘原决定"]').value,original.id);
  await click(panel,'引用原决定开始复盘');assert.ok(panel.querySelector('[aria-label="复盘标题"]'));
  assert.equal(calls.some(a=>a==='finance'||a.startsWith('investment_review')),false);
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri}
});


test('monthly and quarterly meeting previews use the original period and reject a mismatched period without replacing input',async()=>{
 const original=fixture.reopened.typed_decision_view.decisions[0];
 for(const frequency of ['monthly','quarterly']){
  const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);let wrong=true,preview;const calls=[];
  const period={index:0,label:frequency==='monthly'?'2024-01':'2024-Q1',calendar_start_ms:1704038400000,from_ms:1704038399999,to_ms:frequency==='monthly'?1706716799999:1711900799999,due_ms:frequency==='monthly'?1706716800000:1711900800000},unchanged=JSON.stringify(period);
  const request=async o=>{calls.push(o.action);if(o.action==='typed_decision_view')return fixture.reopened;if(o.action==='ordinary_review_prepare'){assert.deepEqual(o.draft.meeting,{calendar:{frequency,start_month:'2024-01',offset_minutes:480},index:0});preview={token:'meeting-preview',owner:original.sources.ordinary.scope.owner,prepared_ms:Date.now(),draft:structuredClone(o.draft),sources:{scope:original.sources.ordinary.scope,security:original.sources.ordinary.security,known_ms:Date.now(),decisions:[original],period:{...period,index:wrong?1:0}}};return {ordinary_review_preview:preview}}if(o.action==='ordinary_review_finish'){assert.equal(o.publish,false);return {ordinary_review_cancelled_token:o.token}}throw Error('Unexpected meeting action '+o.action)};
  try{
   await act(async()=>root.render(h(OrdinaryReviewPanel,{journalTask:'edit',readonly:false,securities:fixture.boot.securities,request,seed:{decisionId:original.id,revision:1}})));await click(host,'读取原决定');await click(host,'引用原决定开始复盘');for(const label of ['复盘标题','原判断核对','观察到的结果','纪律与风险','替代解释','资料缺口','本版复盘原因','行动内容'])await change(host,label,label+'：保留原月季资料');await change(host,'行动目标时间','2030-01-01T00:00');await act(async()=>host.querySelector('[aria-label="归档为月季会议"]').click());await change(host,'公共会议频率',frequency);await change(host,'公共会议起始月','2024-01');await click(host,'预览公共复盘');assert.equal(!!host.querySelector('[aria-label="公共复盘预览"]'),false);assert.equal(host.querySelector('[aria-label="复盘标题"]').value,'复盘标题：保留原月季资料');wrong=false;await click(host,'预览公共复盘');const view=host.querySelector('[aria-label="会议归档期间"]');assert.ok(view);const values=[...view.querySelectorAll('dd')].map(e=>e.textContent);assert.ok(values.includes(frequency==='monthly'?'2024年1月':'2024年第1季度'));assert.ok(values.includes('UTC+08:00（固定）'));assert.ok(values.includes('2023-12-31 16:00:00.000 UTC'));assert.equal(JSON.stringify(period),unchanged);await click(host,'取消公共复盘预览');assert.equal(host.querySelector('[aria-label="公共会议频率"]').value,frequency);assert.equal(host.querySelector('[aria-label="公共会议起始月"]').value,'2024-01');assert.equal(calls.filter(x=>x==='ordinary_review_finish').length,1);
  }finally{await act(async()=>root.unmount());host.remove()}
 }
});
