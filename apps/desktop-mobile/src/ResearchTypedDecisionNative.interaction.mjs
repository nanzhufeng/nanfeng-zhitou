import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g12-research-decision-native-actual-02.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:el.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);el.dispatchEvent(new window.Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,false);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,10))})}
async function check(c,label){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>el.click())}

test('actual Native research v1 becomes a typed decision and retrospective canonical link, retaining frozen v1 after research v2 and reopen',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const d=actual.saved.typed_decision_frozen,source=actual.original,security=actual.initial.securities.find(s=>s.instrument===d.draft.instrument);
 let seed,saves=0,links=0,reopened=false;const openedResearch=[],openedTrades=[],reviews=[];
 const request=async o=>{
  if(o.action==='research_view')return actual.research;
  if(o.action==='valuation_view'){assert.deepEqual(o.selection,{catalog:d.draft.catalog,entity:d.draft.instrument});return actual.references}
  if(o.action==='typed_decision_listings')return actual.listings;
  if(o.action==='typed_decision_view')return reopened?actual.reopened:links?actual.reopened:saves?actual.readSaved:actual.initial;
  if(o.action==='typed_decision_prepare'){
   const expected=actual.preview.typed_decision_preview.draft;
   assert.deepEqual(o.draft,{...expected,opportunity_id:expected.opportunity_id??null},'the complete UI request must be the actual Native preview input');
   return actual.preview;
  }
  if(o.action==='typed_decision_finish'){assert.equal(o.token,actual.preview.typed_decision_preview.token);assert.equal(o.confirmed,true);assert.equal(o.publish,true);saves++;return actual.saved}
  if(o.action==='execution_link_choices'){assert.equal(o.decision_id,d.id);return actual.choices}
  if(o.action==='execution_link_prepare'){assert.deepEqual(o.draft,{decision_id:d.id,kind:{kind:'attach',trade_ids:[actual.trade.id]},retrospective:true,reason:'Explicitly associate an already recorded buy',purchase_tranche:null});return actual.linkPreview}
  if(o.action==='execution_link_finish'){assert.equal(o.token,actual.linkPreview.execution_link_preview.token);assert.equal(o.confirmed,true);assert.equal(o.publish,true);links++;return actual.linked}
  throw Error('unexpected '+o.action);
 };
 const renderDecision=()=>root.render(h(TypedDecisionPanel,{readonly:false,securities:[security],request,seed,journal:true,onOpenResearch:t=>openedResearch.push(t),onOpenTrade:t=>openedTrades.push(t),onStartReview:id=>reviews.push(id)}));
 try{
  await act(async()=>root.render(h(ResearchPanel,{readonly:false,securities:[security],request,onDecisionHandoff:t=>{seed=t}})));
  await change(c,'研究证券',security.instrument);await change(c,'已有研究',`${source.frozen_candidate.thesis_id}:${source.frozen_candidate.branch}`);
  await click(c,'引用此正式版本写入投资日志');assert.equal(seed.publicationId,source.id);
  await act(async()=>renderDecision());
  await click(c,'引用此正式研究建立决定草稿');
  await change(c,'决定账户',actual.account);await change(c,'决定上市线',`${d.sources.listing.id}:${d.sources.listing.revision}`);
  await change(c,'决定标题','G12 original research buy decision');await change(c,'类型化日志阶段','decision');await change(c,'投资动作','buy');
  for(const [label,value] of [['计划价格','10'],['计划数量','2'],['计划成交金额（不含费税）','20'],['计划量值缺失或不适用说明','No portfolio target weight declared'],['决定理由','Retain original published evidence'],['核心假设','growth'],['最大风险','cost'],['逻辑失效条件','decline'],['替代方案','wait'],['机会成本','cash'],['未来验证指标','next report'],['本版决定记录原因','human first record'],['本人决定信心度','60']])await change(c,label,value);
  await change(c,'决定验证日期',new Date(d.draft.body.validation_ms).toISOString().slice(0,10));
  await change(c,'快照UTC时差小时',String(actual.offset/60));
  await click(c,'预览投资日志');await check(c,'确认投资日志');await click(c,'确认保存投资决定');
  assert.equal(saves,1);assert.equal(c.querySelector('[aria-label="决定标题"]').value,'');assert.equal(c.textContent.includes('已保存人工决定并重读精确版本'),true);
  await click(c,'读取可关联规范成交');await check(c,`选择规范成交 ${actual.trade.id}`);await check(c,'确认事后成交关联');await change(c,'规范成交关联理由','Explicitly associate an already recorded buy');
  await click(c,'预览规范成交关联');await check(c,'确认规范成交关联');await click(c,'确认保存成交关联');
  assert.equal(links,1);assert.equal(c.textContent.includes('事后关联，不证明成交前已有本版决定'),true);
  reopened=true;await act(async()=>root.unmount());const reopenedRoot=createRoot(c);await act(async()=>reopenedRoot.render(h(TypedDecisionPanel,{readonly:true,securities:[security],request,journal:true,targetId:d.id,targetRevision:1,onOpenTrade:t=>openedTrades.push(t),onOpenResearch:t=>openedResearch.push(t)})));
  const frozen=c.querySelector(`[aria-label="决定版本 ${d.id}"]`);assert.equal(frozen.open,true);assert.equal(frozen.textContent.includes(source.frozen_candidate.body),true);assert.equal(frozen.textContent.includes('Later evidence must not rewrite'),false);
  const b=c.querySelector(`button[aria-label="打开原成交 ${actual.trade.id}"]`);assert.ok(b);await act(async()=>b.click());assert.deepEqual(openedTrades,[{accountId:actual.account,tradeId:actual.trade.id}]);
  assert.equal(actual.revised.research_view.report.publications.length,2);assert.equal(actual.decisionBytesPreserved,true);assert.equal(saves,1);assert.equal(links,1);
  await act(async()=>reopenedRoot.unmount());
 }finally{await act(async()=>root.unmount());c.remove()}
});
