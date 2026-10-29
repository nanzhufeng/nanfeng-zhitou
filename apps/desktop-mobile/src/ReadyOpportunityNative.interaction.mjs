import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g13-ready-native-actual-02.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:el.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);el.dispatchEvent(new window.Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,false,text);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,10))})}
async function check(c,label){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>el.click())}

test('actual complete frozen portfolio enters normal opportunity form, explicit human decision, and readonly reopen',async()=>{
 const c=document.createElement('div');document.body.append(c);let root=createRoot(c);
 const o=actual.prepareRequest.observation,d=actual.decisionSaved.typed_decision_frozen,security=actual.initial.securities.find(s=>s.instrument===o.scope.entity);
 const oldNow=Date.now,oldUuid=crypto.randomUUID;
 let seed,observations=0,decisions=0,prepares=0;
 const requests=[];
 const request=async operation=>{
  requests.push(operation);
  if(operation.action==='valuation_view'){assert.deepEqual(operation.selection,{catalog:o.scope.catalog,entity:o.scope.entity});const response=observations?actual.readSaved:actual.initial;assert.ok(response.valuation_view.facts.some(f=>f.kind==='publication'&&f.value.id===o.valuation.id));assert.ok(response.valuation_view.research.some(f=>f.kind==='evidence'&&f.fact.id===o.price_evidence.evidence_id));return {...response,valuation_view:{...response.valuation_view,publication_fingerprints:{[o.valuation.id]:o.valuation.fingerprint},evidence_fingerprints:{[o.price_evidence.evidence_id]:o.price_evidence.fingerprint}}}}
  if(operation.action==='summary_history')return actual.summaries;
  if(operation.action==='valuation_portfolio_source'||operation.action==='valuation_concentration_inventory'){
   assert.deepEqual(operation,{action:operation.action,summary_id:actual.prepareRequest.summary_id,selection:{catalog:o.scope.catalog,entity:o.scope.entity}});
   return operation.action==='valuation_portfolio_source'?actual.source:actual.inventory;
  }
  if(operation.action==='valuation_observation_from_summary_concentration_prepare'){assert.deepEqual(operation,actual.prepareRequest,'complete outgoing observation, summary and every mapping must match actual Native input');prepares++;return actual.preview}
  if(operation.action==='valuation_observation_finish'){assert.deepEqual(operation,actual.finishRequest);observations++;return actual.saved}
  if(operation.action==='typed_decision_listings'){assert.deepEqual(operation,{action:'typed_decision_listings',catalog:o.scope.catalog});return actual.listings}
  if(operation.action==='typed_decision_view')return decisions?actual.decisionReopened:actual.decisionInitial;
  if(operation.action==='typed_decision_prepare'){assert.deepEqual(operation,{action:'typed_decision_prepare',draft:actual.decisionPreview.typed_decision_preview.draft});return actual.decisionPreview}
  if(operation.action==='typed_decision_finish'){assert.deepEqual(operation,{action:'typed_decision_finish',token:actual.decisionPreview.typed_decision_preview.token,publish:true,confirmed:true});decisions++;return actual.decisionSaved}
  throw Error('Unexpected '+operation.action);
 };
 try{
  Date.now=()=>o.recorded_ms;crypto.randomUUID=()=>o.id;
  await act(async()=>root.render(h(ValuationPanel,{readonly:false,securities:[security],request,onDecisionHandoff:value=>{seed=value}})));
  await change(c,'估值证券',o.scope.entity);await click(c,'读取估值与机会');await click(c,'读取本人冻结汇总');
  await change(c,'机会组合冻结汇总',actual.prepareRequest.summary_id);await click(c,'读取所选证券的冻结组合来源');
  const mapping=[...c.querySelectorAll('label')].find(el=>el.textContent.includes('将上述完整类别映射用于集中度门禁')).querySelector('input');await act(async()=>mapping.click());
  await change(c,`类别 ${security.symbol}`,actual.prepareRequest.mappings[0].category);
  await change(c,'观察所用正式估值',o.valuation.id);await change(c,'观察价格',o.price);await change(c,'价格公共事实证据',o.price_evidence.evidence_id);
  for(const [label,value] of [['研究结论有效性','valid'],['证据质量','complete'],['最新财报已处理','yes'],['冷静期已过','yes'],['含费税订单预算','100'],['最低现金保留','500'],['可执行流动性','200'],['仓位上限（0 至 1）','0.2'],['集中度上限（0 至 1）','0.3'],['观察有效期 UTC',new Date(o.valid_until_ms).toISOString().slice(0,16)],['机会观察审阅依据',o.assessment_reason]])await change(c,label,value);
  await check(c,'确认人工机会条件');await click(c,'预览人工机会观察条件');assert.equal(prepares,1,JSON.stringify([...c.querySelectorAll('[role=status],[role=alert]')].map(e=>e.textContent.slice(0,1000))));
  const save=[...c.querySelectorAll('button')].find(el=>el.textContent==='确认保存机会观察');assert.equal(save.disabled,true);
  await check(c,'确认人工机会观察');await click(c,'确认保存机会观察');assert.equal(observations,1);assert.ok(c.textContent.includes('待人工审阅'));
  await click(c,'引用此精确机会观察建立投资决定草稿');assert.deepEqual(seed,{kind:'opportunity',catalog:o.scope.catalog,instrument:o.scope.entity,publicationId:o.valuation.id,observationId:o.id});
  await act(async()=>root.render(h(TypedDecisionPanel,{readonly:false,securities:[security],request,seed,journal:true})));
  await click(c,'引用此机会建立决定草稿');await change(c,'决定账户',actual.account);await change(c,'决定上市线',`${d.sources.listing.id}:${d.sources.listing.revision}`);await change(c,'投资动作','watch');
  for(const [key,label] of [['title','决定标题'],['missing_values','计划量值缺失或不适用说明'],['reason','决定理由'],['assumptions','核心假设'],['risks','最大风险'],['invalidation','逻辑失效条件'],['alternatives','替代方案'],['opportunity_cost','机会成本'],['validation_metric','未来验证指标'],['revision_reason','本版决定记录原因']])await change(c,label,d.draft.body[key]);
  await change(c,'本人决定信心度','60');await change(c,'决定验证日期',new Date(d.draft.body.validation_ms).toISOString().slice(0,10));await change(c,'快照UTC时差小时',String(actual.offset/60));
  await click(c,'预览投资日志');await check(c,'确认投资日志');await click(c,'确认保存投资决定');assert.equal(decisions,1);
  await act(async()=>root.unmount());root=createRoot(c);
  await act(async()=>root.render(h(TypedDecisionPanel,{readonly:true,securities:[security],request,journal:true,targetId:d.id,targetRevision:1})));
  const frozen=c.querySelector(`[aria-label="决定版本 ${d.id}"]`);assert.ok(frozen);assert.equal(frozen.open,true);assert.ok(frozen.textContent.includes(o.id));
  assert.deepEqual(actual.decisionSaved.typed_decision_frozen,actual.decisionReopened.typed_decision_view.decisions[0]);
  assert.deepEqual(actual.preview.valuation_observation_preview.observation,actual.reopened.valuation_view.reports[0].observation);
  console.log(JSON.stringify({statuses:[...c.querySelectorAll('[role=status]')].map(e=>e.textContent),tail:c.textContent.slice(-600),actions:requests.map(o=>o.action)}));assert.equal(prepares,1);assert.equal(observations,1);assert.equal(decisions,1);assert.ok(requests.length>10);
 }finally{Date.now=oldNow;crypto.randomUUID=oldUuid;await act(async()=>root.unmount());c.remove()}
});
