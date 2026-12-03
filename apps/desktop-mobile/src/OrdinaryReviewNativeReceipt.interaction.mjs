import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const fixture=JSON.parse(readFileSync(new URL('./fixtures/ordinary-review/android-preview-20261107.json',import.meta.url),'utf8'));
const native=fixture.receipt.ordinary_review_preview;
const original=native.sources.decisions[0];
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node','MutationObserver'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const uuid=crypto.randomUUID;crypto.randomUUID=()=>native.draft.body.actions[0].id;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {JournalPageWorkspace}=await server.ssrLoadModule('/src/JournalPageWorkspace.tsx');
after(async()=>{crypto.randomUUID=uuid;await server.close();await window.happyDOM.close()});
function visible(e){if(e.closest('[hidden]'))return false;for(let p=e.parentElement;p;p=p.parentElement)if(p.tagName==='DETAILS'&&!p.open&&!p.querySelector('summary')?.contains(e))return false;return true}
async function click(host,label){const a=[...host.querySelectorAll('button,input[type=checkbox]')].filter(e=>visible(e)&&(e.textContent.trim()===label||e.getAttribute('aria-label')===label));assert.equal(a.length,1,label);assert.equal(a[0].disabled,false,label);await act(async()=>{a[0].click();await new Promise(r=>setTimeout(r,5))})}
async function fill(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}))})}
const labels={title:'复盘标题',original_judgment:'原判断核对',observed_result:'观察到的结果',discipline_and_risks:'纪律与风险',alternative_explanation:'替代解释',data_gaps:'资料缺口',revision_reason:'本版复盘原因'};
async function setup(request){const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);await act(async()=>root.render(h(JournalPageWorkspace,{active:true,heading:h('h1',null,'研究'),readonly:false,securities:fixture.securities,request,reviewSeed:{decisionId:original.id,revision:1},onStartReview(){},onChooseSecurity(){}})));await click(host,'读取原决定');await click(host,'引用原决定开始复盘');for(const [key,label] of Object.entries(labels))await fill(host,label,native.draft.body[key]);await fill(host,'行动内容',native.draft.body.actions[0].text);await fill(host,'行动目标时间','2026-11-08T12:00');return {host,async close(){await act(async()=>root.unmount());host.remove()}}}

test('Android ordinary preview accepts identical values with native field order; cancel preserves draft and saves nothing',async()=>{
 let cancelled=0;const ui=await setup(async o=>{
  if(o.action==='typed_decision_view')return {typed_decision_view:{decisions:[original]}};
  if(o.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};
  if(o.action==='ordinary_review_prepare'){assert.deepEqual(o.draft,native.draft);assert.notEqual(JSON.stringify(o.draft),JSON.stringify(native.draft));return structuredClone(fixture.receipt)}
  if(o.action==='ordinary_review_finish'){assert.equal(o.publish,false);assert.equal(o.confirmed,false);assert.equal(o.token,native.token);cancelled++;return {ordinary_review_cancelled_token:o.token}}
  throw Error('Unexpected action '+o.action);
 });
 try{await click(ui.host,'预览公共复盘');assert.ok(ui.host.querySelector('[aria-label="公共复盘预览"]'),'real Android receipt must open preview');assert.equal(cancelled,0);await click(ui.host,'取消公共复盘预览');assert.equal(cancelled,1);assert.equal(ui.host.querySelector('[aria-label="公共复盘预览"]'),null);assert.equal(ui.host.querySelector('[aria-label="复盘标题"]').value,native.draft.body.title)}finally{await ui.close()}
});

test('changed values in an ordinary preview remain rejected, without saving or clearing the draft',async()=>{
 const ui=await setup(async o=>{if(o.action==='typed_decision_view')return {typed_decision_view:{decisions:[original]}};if(o.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};if(o.action==='ordinary_review_prepare'){const r=structuredClone(fixture.receipt);r.ordinary_review_preview.draft.body.actions[0].due_ms++;return r}throw Error('No finish expected')});
 try{await click(ui.host,'预览公共复盘');assert.equal(ui.host.querySelector('[aria-label="公共复盘预览"]'),null);assert.match(ui.host.textContent,/公共复盘预览范围、会议期间或原来源不一致/);assert.equal(ui.host.querySelector('[aria-label="复盘标题"]').value,native.draft.body.title)}finally{await ui.close()}
});

// Synthetic transport permutations exercise save/recovery; only the fixture above is a captured Native receipt.
const wire=value=>Array.isArray(value)?value.map(wire):value&&typeof value==='object'?Object.fromEntries(Object.keys(value).sort().map(k=>[k,wire(value[k])])):value;
for(const lost of [false,true])test(`ordinary save${lost?' with lost reply':''} reads the exact version and preserves the original on revision`,async()=>{
 let preview,history=[],published=0;const frozenOriginal=structuredClone(original);
 const ui=await setup(async o=>{
  if(o.action==='typed_decision_view')return {typed_decision_view:{decisions:[original]}};
  if(o.action==='ordinary_review_view')return {ordinary_review_view:{history:wire(history)}};
  if(o.action==='ordinary_review_prepare'){preview=wire({...native,token:`synthetic-preview-${published}`,draft:o.draft});return {ordinary_review_preview:structuredClone(preview)}};
  if(o.action==='ordinary_review_finish'){assert.equal(o.publish,true);assert.equal(o.confirmed,true);assert.equal(o.token,preview.token);const id=`synthetic-review-${++published}`;const saved={id,owner:preview.owner,author:'human',created_ms:preview.prepared_ms+published,root:history[0]?.root??id,version:published,preview_token:preview.token,draft:structuredClone(preview.draft),sources:structuredClone(preview.sources)};history.push(saved);if(lost)throw Error('Synthetic reply lost after save');return {ordinary_review_frozen:saved}};
  throw Error('Unexpected action '+o.action);
 });
 try{
  await click(ui.host,'预览公共复盘');await click(ui.host,'确认公共复盘');await click(ui.host,'确认保存公共复盘');if(lost){assert.match(ui.host.textContent,/保存结果未知/);await click(ui.host,'核对公共复盘保存状态')}
  assert.equal(published,1);assert.ok(visible(ui.host.querySelector('[data-journal-record="synthetic-review-1"]')));assert.equal(ui.host.querySelector('[aria-label="公共复盘预览"]'),null);assert.equal(ui.host.textContent.includes('公共复盘已保存并精确重读'),false);
  const first=structuredClone(history[0]);await click(ui.host,'修订此公共复盘');await fill(ui.host,'本版复盘原因','Synthetic revision: preserve the original');await fill(ui.host,'观察到的结果','Synthetic revision only; no investment outcome');await click(ui.host,'预览公共复盘');await click(ui.host,'确认公共复盘');await click(ui.host,'确认保存公共复盘');if(lost)await click(ui.host,'核对公共复盘保存状态');
  assert.equal(published,2);assert.deepEqual(history[0],first);assert.deepEqual(original,frozenOriginal);assert.equal(history[1].draft.parent,first.id);assert.ok(visible(ui.host.querySelector('[data-journal-record="synthetic-review-2"]')));
 }finally{await ui.close()}
});
