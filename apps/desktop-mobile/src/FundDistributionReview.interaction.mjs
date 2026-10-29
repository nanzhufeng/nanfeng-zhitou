import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(readFileSync(new URL('../../../.runtime/g10-independent-native-actual-03.json',import.meta.url),'utf8'));
const proofs=dto.contribution.mixed_fund_factors.items.find(i=>i.distribution).distribution.originals;
const v7=JSON.parse(readFileSync(new URL('../../../.runtime/g10-repeat-cost-v7-native-actual-01.json',import.meta.url),'utf8'));
const repeatedProof=v7.contribution.mixed_fund_factors.items.find(i=>i.distribution).distribution.originals.at(-1);
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundOriginalArchive}=await server.ssrLoadModule('/src/FundOriginalArchive.tsx');
const {PortfolioReturnsPanel}=await server.ssrLoadModule('/src/PortfolioReturnsPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);assert.equal(e.disabled,false,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
function button(c,text){const b=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(b,text);return b}
function disabled(e){return e.disabled||Boolean(e.closest('fieldset[disabled]'))}
async function click(c,text){const b=button(c,text);assert.equal(b.disabled,false,text);await act(async()=>b.click())}
// Exact Native publication/document values; transport metadata and responses below
// are explicit isolated IPC fixtures, not a new Native prepare/confirm receipt.
function fixture({lost=false,proof=proofs[2],mutatePreview=p=>p}={}){
 const p=proof.publication,profile='synthetic-profile';let preview,publications=[],submits=0,dirty=false,locked=false;
 const original={id:p.original_id,document_sha256:p.original_sha256,document:proof.document,scope:{owner:p.identity.owner,profile_id:profile,account_reference:p.identity.account,platform:'southern'},canonical_source:{archive:'isolated-native-document.json'},published_ms:Number(p.published_ms),collected_ms:Number(p.published_ms)+1};
 const actions=[];
 const request=async o=>{actions.push(o);
  if(o.action==='fund_originals')return {fund_originals:{rows:[{id:original.id,sha256:original.document_sha256,label:'实际 Native 独立权益原文'}],next_offset:null}};
  if(o.action==='fund_view')return {fund_view:{files:[{account_reference:p.identity.account,account_label:'隔离账户',receipt:{},file:{id:p.statement_id,profile_id:profile,name:'confirmed.json',parsed:{fund_code:'SYNTHETIC'}}},{account_reference:'other-account',receipt:{},file:{id:'other-statement',profile_id:profile,parsed:{}}}]}};
  if(o.action==='fund_original_candidate')return {fund_account_original:structuredClone(original)};
  if(o.action==='fund_distribution_prepare'){preview=mutatePreview({id:p.receipt_id,draft:o.draft,identity:p.identity,rights:p.rights,original:structuredClone(original),prepared_ms:p.known_ms,...(p.supersedes_original_id?{supersedes_original_id:p.supersedes_original_id}:{}),...(p.cost_events?{cost_events:p.cost_events}:{})});return {fund_distribution_preview:structuredClone(preview)}};
  if(o.action==='fund_distribution_confirm'){submits++;assert.equal(o.confirmed,true);assert.deepEqual(o.preview,preview);publications=[structuredClone(p)];if(lost)throw Error('isolated lost confirm response');return {fund_distribution_receipt:{preview:structuredClone(preview),recorded_ms:p.known_ms}}};
  if(o.action==='fund_distribution_history')return {fund_distribution_history:structuredClone(publications)};
  if(o.action==='fund_account_original_scope')return {fund_account_original_scope:original.scope};
  throw Error(`unexpected ${o.action}`);
 };
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const props={profileId:profile,accountReference:p.identity.account,disabled:false,request,onDirtyChange:v=>{dirty=v},onLockedChange:v=>{locked=v}};
 return {c,root,props,p,original,actions,get submits(){return submits},get dirty(){return dirty},get locked(){return locked},set history(v){publications=v},async close(){await act(async()=>root.unmount());c.remove()}};
}
async function prepare(f){await click(f.c,'读取独立权益原件与确认基金');assert.equal(f.c.querySelector('[aria-label="权益确认基金"]').options.length,2);await change(f.c,'权益确认基金',f.p.statement_id);await change(f.c,'独立权益原件',f.original.id);await change(f.c,'权益审阅理由','逐项核对实际原件与账户');await click(f.c,'预览独立权益发布')}
test('archive public flow exposes independent actual cost dates before human publication and clears the draft only on a matching receipt',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await prepare(f);
  assert.match(f.c.textContent,/实际扣费日 1970-01-01T00:00:00.230Z/);assert.match(f.c.textContent,/实际扣税日 1970-01-01T00:00:00.240Z/);assert.match(f.c.textContent,/原件披露 1970-01-01T00:00:00.240Z/);assert.ok(f.c.textContent.includes(`审阅知识时点 ${new Date(Number(f.p.known_ms)).toISOString()}`));
  assert.equal(button(f.c,'发布独立权益来源').disabled,true);assert.equal(f.dirty,true);await act(async()=>f.c.querySelector('[aria-label="确认独立权益来源"]').click());await click(f.c,'发布独立权益来源');assert.equal(f.submits,1);assert.equal(f.dirty,false);assert.equal(f.locked,false);assert.match(f.c.textContent,/独立权益来源已发布/);await click(f.c,'读取独立权益发布历史');assert.ok(f.c.textContent.includes(f.p.receipt_id));assert.equal(f.actions.some(o=>o.action==='fund_original_archive'||o.action==='fund_order_confirm'),false);
 }finally{await f.close()}
});
test('zero actual costs are readable without manufacturing deduction dates',async()=>{
 const f=fixture({proof:proofs[0]});try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await prepare(f);assert.match(f.c.textContent,/实际费用 0 · 未发生扣费/);assert.match(f.c.textContent,/实际税款 0 · 未发生扣税/);assert.doesNotMatch(f.c.textContent,/实际扣费日|实际扣税日/)}finally{await f.close()}
});
test('v7 archive preview and lost receipt bind complete events and parent to the selected owner original',async()=>{
 const f=fixture({lost:true,proof:repeatedProof});try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await prepare(f);assert.match(f.c.textContent,/冲销回补 2 USD/);assert.match(f.c.textContent,/被冲销事件 native-fee-second/);assert.match(f.c.textContent,/实际日 1970-01-01T00:00:00.247Z/);await act(async()=>f.c.querySelector('[aria-label="确认独立权益来源"]').click());await click(f.c,'发布独立权益来源');
  for(const mutation of ['events','parent']){const bad=structuredClone(f.p);if(mutation==='events')bad.cost_events[2].event_id='changed-history';else bad.supersedes_original_id='wrong-parent';f.history=[bad];await click(f.c,'核对本次权益发布');assert.equal(f.locked,true,mutation);assert.equal(f.submits,1);}
  f.history=[f.p];await click(f.c,'核对本次权益发布');assert.equal(f.locked,false);await click(f.c,'读取独立权益发布历史');assert.match(f.c.textContent,/native-fee-reversal/);assert.ok(f.c.textContent.includes(f.p.original_sha256));
 }finally{await f.close()}
 for(const mutation of ['owner','events','parent']){const f=fixture({proof:repeatedProof,mutatePreview:p=>{p=structuredClone(p);if(mutation==='owner')p.identity.owner='other-owner';if(mutation==='events')p.cost_events=[];if(mutation==='parent')p.supersedes_original_id='wrong-parent';return p}});try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await prepare(f);assert.equal(f.c.querySelector('[aria-label="确认独立权益来源"]'),null,mutation);assert.equal(f.submits,0);}finally{await f.close()}}
});
test('lost publication response keeps inputs locked, rejects mismatched history and recovers from exactly one matching publication',async()=>{
 const f=fixture({lost:true});try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await prepare(f);await act(async()=>f.c.querySelector('[aria-label="确认独立权益来源"]').click());await click(f.c,'发布独立权益来源');assert.equal(f.locked,true);assert.equal(f.dirty,true);assert.equal(button(f.c,'发布独立权益来源').disabled,true);assert.equal(f.c.querySelector('[aria-label="权益审阅理由"]').disabled,true);
  for(const mutation of ['owner','sha','statement','rights','duplicate']){const bad=structuredClone(f.p);if(mutation==='owner')bad.identity.owner='a'.repeat(32);if(mutation==='sha')bad.original_sha256='0'.repeat(64);if(mutation==='statement')bad.statement_id='wrong';if(mutation==='rights')bad.rights.amount='999';f.history=mutation==='duplicate'?[bad,bad]:[bad];await click(f.c,'核对本次权益发布');assert.equal(f.locked,true,mutation);assert.equal(f.submits,1);assert.match(f.c.textContent,/历史不一致/)}
  f.history=[f.p];await click(f.c,'核对本次权益发布');assert.equal(f.locked,false);assert.equal(f.dirty,false);assert.equal(f.submits,1);assert.match(f.c.textContent,/独立权益来源已发布/);
 }finally{await f.close()}
});
test('a complete history with a different receipt retains inputs for a fresh human review',async()=>{
 const f=fixture({lost:true});try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await prepare(f);await act(async()=>f.c.querySelector('[aria-label="确认独立权益来源"]').click());await click(f.c,'发布独立权益来源');f.history=[{...f.p,receipt_id:'other-receipt'}];await click(f.c,'核对本次权益发布');assert.equal(f.locked,false);assert.equal(f.dirty,true);assert.equal(f.c.querySelector('[aria-label="权益审阅理由"]').value,'逐项核对实际原件与账户');assert.equal(button(f.c,'发布独立权益来源').disabled,true);assert.match(f.c.textContent,/未发现本次收据/);assert.equal(f.submits,1)}finally{await f.close()}
});
test('selected archive form and child distribution draft cannot be edited concurrently',async()=>{
 const f=fixture();try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await click(f.c,'准备当前账户首份原件');await click(f.c,'读取独立权益原件与确认基金');await change(f.c,'权益确认基金',f.p.statement_id);assert.equal(disabled(f.c.querySelector('[aria-label="原报告来源"]')),true);assert.equal(disabled(f.c.querySelector('[aria-label="原报告正文"]')),true);await change(f.c,'权益确认基金','');assert.equal(disabled(f.c.querySelector('[aria-label="原报告来源"]')),false);await change(f.c,'原报告来源','parent.txt');assert.equal(f.c.querySelector('[aria-label="权益确认基金"]').disabled,true);assert.equal(button(f.c,'读取独立权益原件与确认基金').disabled,true)}finally{await f.close()}
});
test('v4 period coverage displays and submits the exact Native reference list and refuses missing references',async()=>{
 for(const missing of [false,true]){
  const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
  const q=dto.preview.report.draft.query;
  try{await act(async()=>root.render(h(PortfolioReturnsPanel,{query:q.summary,readonly:false,revision:0,context:{from_ms:q.from_ms,label:'actual Native period'},request:async o=>{calls.push(o);if(o.action==='portfolio_return_sources')return {portfolio_return_sources:dto.sources};if(o.action==='portfolio_return_prepare'){const preview=structuredClone(dto.preview);preview.report.draft=o.draft;if(missing)delete preview.period_source_refs;return {portfolio_return_preview:preview}};if(o.action==='portfolio_return_finish')return {portfolio_return_frozen:{...dto.frozen,report:{...dto.frozen.report,draft:calls.find(o=>o.action==='portfolio_return_prepare').draft}}};if(o.action==='portfolio_return_contribution')return {portfolio_return_contribution:dto.contribution};throw Error(o.action)}})));
   await click(c,'读取范围收益来源');await change(c,'收益审阅说明','逐项审阅 actual Native 来源');await act(async()=>c.querySelector('[aria-label="确认收益口径"]').click());await click(c,'预览范围收益');
   if(!missing){for(const ref of dto.preview.period_source_refs)assert.ok(c.textContent.includes(ref));}
   await act(async()=>{c.querySelector('[aria-label="声明完整期间覆盖"]').click();c.querySelector('[aria-label="确认冻结收益"]').click()});await change(c,'完整期间覆盖理由','本人核对完整经济流和独立权益原件');await click(c,'冻结范围收益');
   const finish=calls.filter(o=>o.action==='portfolio_return_finish'&&o.publish);
   if(missing){assert.equal(finish.length,0);assert.match(c.textContent,/独立权益完整来源/)}else{assert.equal(finish.length,1);assert.deepEqual(finish[0].period_coverage.source_refs,dto.preview.period_source_refs);assert.equal(finish[0].period_coverage.owner,dto.preview.owner)}
  }finally{await act(async()=>root.unmount());c.remove()}
 }
});
