import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.requestAnimationFrame=callback=>window.requestAnimationFrame(callback);globalThis.IS_REACT_ACT_ENVIRONMENT=true;window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act,useState}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {JournalPageWorkspace}=await server.ssrLoadModule('/src/JournalPageWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const visible=e=>!e.closest('[hidden]');
async function click(host,text){const es=[...host.querySelectorAll('button')].filter(e=>visible(e)&&(e.getAttribute('aria-label')===text||e.textContent===text||e.querySelector('strong')?.textContent===text));assert.equal(es.length,1,text);assert.equal(es[0].disabled,false);es[0].focus();await act(async()=>{es[0].click();await new Promise(r=>setTimeout(r,15))});return es[0]}
test('journal log and review share the research heading and restore their exact index origin',async()=>{
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 try{
  await act(async()=>root.render(h(JournalPageWorkspace,{active:true,heading:h('header',{className:'confirmed-research-heading'},h('h1',null,'研究')),readonly:false,securities:[],request:async o=>{calls.push(o.action);throw Error('Read unavailable')},onStartReview(){},onChooseSecurity(){}})));
  for(const [label,title] of [['记录日志','投资日志'],['复盘与会议','复盘与会议']]){
   host.scrollTop=173;const origin=await click(host,label);const panel=host.querySelector('.journal-original-workspace');assert.equal(visible(panel),true);assert.equal([...panel.querySelectorAll('h1')].filter(visible).length,1);assert.equal(panel.querySelector('.workspace-section-heading h2')?.textContent,title);assert.equal(host.scrollTop,0);
   await click(host,'返回日志与会议');assert.equal(host.scrollTop,173);assert.equal(document.activeElement===origin,true);
  }
  assert.deepEqual(calls,['typed_decision_view'],'new record may read public context but must not submit or replace data');
 }finally{await act(async()=>root.unmount());host.remove()}
});

test('revision returns to its exact frozen reading position and replacement confirmation preserves the original draft until accepted',async()=>{
 const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8')),record=fixture.reopened.typed_decision_view.decisions[0],frozen=JSON.stringify(record);
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const request=async o=>{calls.push(o.action);if(o.action==='typed_decision_view')return structuredClone(fixture.reopened);if(o.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};throw Error('No writes in revision navigation')};
 try{
  await act(async()=>root.render(h(JournalPageWorkspace,{active:true,heading:h('header',{className:'confirmed-research-heading'},h('h1',null,'研究')),readonly:false,securities:fixture.boot.securities,request,onStartReview(){},onChooseSecurity(){}})));
  await click(host,'读取记录');const row=[...host.querySelectorAll('.journal-index-row')].find(e=>visible(e)&&e.textContent.includes(record.draft.body.title));assert.ok(row);await act(async()=>{row.focus();row.click();await new Promise(r=>setTimeout(r,20))});host.scrollTop=208;const revise=await click(host,'基于此版修订决定');assert.equal(host.scrollTop,0);assert.equal(host.querySelector('.workspace-section-heading h2').textContent,'修订投资日志');const title=host.querySelector('[aria-label="决定标题"]');assert.equal(title.value,record.draft.body.title);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(title,'保留这份未提交修订');title.dispatchEvent(new Event('input',{bubbles:true}))});
  await click(host,'返回原日志');assert.equal(host.scrollTop,208);assert.equal(document.activeElement===revise,true);assert.equal(visible(host.querySelector('.decision-editor')),false);assert.equal(title.value,'保留这份未提交修订');await click(host,'基于此版修订决定');assert.ok(host.querySelector('[aria-label="确认替换决定草稿"]'));await click(host,'保留当前草稿');assert.equal(title.value,'保留这份未提交修订');assert.equal(document.activeElement===revise,true);assert.equal(host.scrollTop,208);
  await click(host,'基于此版修订决定');host.scrollTop=321;await click(host,'确认放弃草稿并继续');assert.equal(title.value,record.draft.body.title);assert.equal(host.scrollTop,0);await click(host,'返回原日志');assert.equal(host.scrollTop,208);assert.equal(document.activeElement===revise,true);assert.equal(JSON.stringify(record),frozen);assert.ok(calls.every(a=>a==='typed_decision_view'||a==='ordinary_review_view'));
 }finally{await act(async()=>root.unmount());host.remove()}
});


test('accepted new journal is clean after time advances, while a fresh revision remains protected',async()=>{
 const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8')),record=fixture.reopened.typed_decision_view.decisions[0];
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const request=async o=>{calls.push(o.action);if(o.action==='typed_decision_view')return structuredClone(fixture.reopened);if(o.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};throw Error('No writes during new journal navigation')};
 try{
  await act(async()=>root.render(h(JournalPageWorkspace,{active:true,heading:h('header',{className:'confirmed-research-heading'},h('h1',null,'研究')),readonly:false,securities:fixture.boot.securities,request,onStartReview(){},onChooseSecurity(){}})));
  await click(host,'记录日志');const title=host.querySelector('[aria-label="决定标题"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(title,'本轮未保存输入');title.dispatchEvent(new Event('input',{bubbles:true}))});
  await new Promise(r=>setTimeout(r,25));await click(host,'开始新的投资决定');assert.ok(host.querySelector('[aria-label="确认替换决定草稿"]'));assert.equal(title.value,'本轮未保存输入');await click(host,'确认放弃草稿并继续');assert.equal(title.value,'');
  await click(host,'返回日志与会议');const row=[...host.querySelectorAll('.journal-index-row')].find(e=>visible(e)&&e.textContent.includes(record.draft.body.title));assert.ok(row);await act(async()=>{row.click();await new Promise(r=>setTimeout(r,20))});await new Promise(r=>setTimeout(r,25));
  await click(host,'基于此版修订决定');assert.equal(!!host.querySelector('[aria-label="确认替换决定草稿"]'),false,'accepted empty draft must not require another discard');assert.equal(title.value,record.draft.body.title);assert.equal(host.querySelector('.workspace-section-heading h2').textContent,'修订投资日志');
  await click(host,'开始新的投资决定');assert.ok(host.querySelector('[aria-label="确认替换决定草稿"]'),'a revision is still unsaved work');await click(host,'保留当前草稿');assert.equal(title.value,record.draft.body.title);assert.ok(calls.every(a=>['typed_decision_view','ordinary_review_view'].includes(a)));
 }finally{await act(async()=>root.unmount());host.remove()}
});


test('review started from the exact public log returns to its source position and preserves its unsaved review',async()=>{
 const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8')),record=fixture.reopened.typed_decision_view.decisions[0],original=JSON.stringify(record);
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const request=async o=>{calls.push(o.action);if(o.action==='typed_decision_view')return structuredClone(fixture.reopened);if(o.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};throw Error('No review writes in source return test')};
 function Harness(){const [reviewSeed,setSeed]=useState(null);return h(JournalPageWorkspace,{active:true,heading:h('header',{className:'confirmed-research-heading'},h('h1',null,'研究')),readonly:false,securities:fixture.boot.securities,request,reviewSeed,onStartReview:id=>setSeed(p=>({decisionId:id,revision:(p?.revision??0)+1})),onChooseSecurity(){}})}
 try{
  await act(async()=>root.render(h(Harness)));await click(host,'读取记录');const row=[...host.querySelectorAll('.journal-index-row')].find(e=>visible(e)&&e.textContent.includes(record.draft.body.title));await act(async()=>{row.click();await new Promise(r=>setTimeout(r,20))});host.scrollTop=217;const trigger=await click(host,'以此决定开始复盘');assert.equal(host.scrollTop,0);assert.equal(host.querySelector('.workspace-section-heading h2').textContent,'复盘与会议');await click(host,'读取原决定');await click(host,'引用原决定开始复盘');const title=host.querySelector('[aria-label="复盘标题"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(title,'保留从原日志开始的复盘');title.dispatchEvent(new Event('input',{bubbles:true}))});await click(host,'返回原日志');assert.equal(host.scrollTop,217);assert.equal(document.activeElement===trigger,true);assert.equal(title.value,'保留从原日志开始的复盘');await click(host,'以此决定开始复盘');assert.equal(title.value,'保留从原日志开始的复盘');await click(host,'返回原日志');assert.equal(host.scrollTop,217);assert.equal(document.activeElement===trigger,true);assert.equal(JSON.stringify(record),original);assert.ok(calls.every(a=>['typed_decision_view','ordinary_review_view'].includes(a)));
 }finally{await act(async()=>root.unmount());host.remove()}
});


test('review index opens only its exact version, and review revision returns without replacing the mounted draft',async()=>{
 const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8')),decision=fixture.reopened.typed_decision_view.decisions[0],ordinary=decision.sources.ordinary;
 const first={id:'review-one',root:'review-one',version:1,owner:ordinary.scope.owner,author:'human',created_ms:1000,preview_token:'old-preview',draft:{parent:null,instrument:decision.draft.instrument,decision_ids:[decision.id],meeting:null,body:{title:'本人复盘原版',original_judgment:'原判断',observed_result:'原观察',discipline_and_risks:'原风险',alternative_explanation:'其他解释',data_gaps:'原缺口',revision_reason:'原理由',actions:[{id:'action-one',text:'复核原资料',due_ms:1893456000000,state:'planned',outcome:''}]}},sources:{scope:ordinary.scope,security:ordinary.security,known_ms:ordinary.known_ms,decisions:[decision],period:null}};
 first.draft.meeting={calendar:{frequency:'quarterly',start_month:'2024-01',offset_minutes:480},index:0};first.sources.period={index:0,label:'2024-Q1',calendar_start_ms:1704038400000,from_ms:1704038399999,to_ms:1711900799999,due_ms:1711900800000};
 const second=structuredClone(first);second.id='review-two';second.version=2;second.draft.parent=first.id;second.draft.body.title='本人复盘后续';second.created_ms=2000;const frozen=JSON.stringify([first,second]);
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const request=async o=>{calls.push(o.action);if(o.action==='typed_decision_view')return structuredClone(fixture.reopened);if(o.action==='ordinary_review_view')return {ordinary_review_view:{history:structuredClone([first,second])}};throw Error('No writes during review history')};
 try{
  await act(async()=>root.render(h(JournalPageWorkspace,{active:true,heading:h('header',{className:'confirmed-research-heading'},h('h1',null,'研究')),readonly:false,securities:fixture.boot.securities,request,onStartReview(){},onChooseSecurity(){}})));
  await click(host,'读取记录');assert.ok([...host.querySelectorAll('.journal-index-row')].some(row=>row.textContent.includes('2024年第1季度')));const query=host.querySelector('[aria-label="筛选日志与会议"]');for(const text of ['2024-Q1','第1季度','']){await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(query,text);query.dispatchEvent(new Event('input',{bubbles:true}))});assert.equal(host.querySelectorAll('.journal-index-row').length,text?2:3);}const row=[...host.querySelectorAll('.journal-index-row')].find(e=>visible(e)&&e.textContent.includes(second.draft.body.title));await act(async()=>{row.click();await new Promise(r=>setTimeout(r,20))});const record=id=>host.querySelector(`[data-journal-record="${id}"]`);assert.equal(visible(record(second.id)),true);assert.equal(visible(record(first.id)),false);assert.equal(visible(host.querySelector('.review-editor')),false);
  await click(host,'阅读第 1 版 · 本人复盘原版');assert.equal(visible(record(first.id)),true);assert.equal(visible(record(second.id)),false);await click(host,'阅读第 2 版 · 本人复盘后续');host.scrollTop=239;const revise=await click(host,'修订此公共复盘');assert.equal(host.scrollTop,0);const title=host.querySelector('[aria-label="复盘标题"]');assert.equal(title.value,second.draft.body.title);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(title,'保留未保存复盘修订');title.dispatchEvent(new Event('input',{bubbles:true}))});await click(host,'返回原复盘');assert.equal(host.scrollTop,239);assert.equal(revise.disabled,true,'unsaved review still protects the revision entry');assert.equal(document.activeElement===host.querySelector('[data-journal-resume-review]'),true);assert.equal(title.value,'保留未保存复盘修订');assert.equal(visible(host.querySelector('.review-editor')),false);await click(host,'继续编辑复盘');assert.equal(title.value,'保留未保存复盘修订');await click(host,'返回原复盘');assert.equal(document.activeElement===host.querySelector('[data-journal-resume-review]'),true);await click(host,'返回日志与会议');assert.equal(JSON.stringify([first,second]),frozen);assert.ok(calls.every(a=>['typed_decision_view','ordinary_review_view'].includes(a)));
 }finally{await act(async()=>root.unmount());host.remove()}
});
