import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {OpportunityObservationForm,createOpportunityObservation}=await server.ssrLoadModule('/src/OpportunityObservationForm.tsx');
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

for(const trigger of ['edit','reload summaries','reload source','switch summary'])test(`private observation preserves preview and source after failed ${trigger} cancellation, and accepts native success`,async()=>{
 const calls=[];let failCancel=true;
 const request=async operation=>{
  calls.push(operation);
  if(operation.action==='valuation_view')return {valuation_view:{scope,publication_fingerprints:{[publication.id]:publication.reference_fingerprint},evidence_fingerprints:{[evidence.id]:evidence.reference_fingerprint},research:[{kind:'evidence',fact:evidence}],facts:[{kind:'publication',value:publication}],calculations:[],reports:[]}};
  if(operation.action==='summary_history')return {summary_history:[{id:source.summary_id,created_ms:source.as_of_ms},{id:'8'.repeat(32),created_ms:source.as_of_ms}]};
  if(operation.action==='valuation_portfolio_source')return {valuation_portfolio_source:source};
  if(operation.action==='valuation_concentration_inventory')return {valuation_concentration_inventory:{positions:[]}};
  if(operation.action==='valuation_observation_from_summary_prepare')return previewReply('private-preview',operation.observation);
  if(operation.action==='valuation_observation_finish'){
   assert.equal(operation.publish,false);assert.equal(operation.token,'private-preview');
   if(failCancel)throw Error('private cancellation transport failed');
   // Existing private Native response has no ordinary cancelled-token field.
   return {};
  }
  throw Error(`unexpected ${operation.action}`);
 };
 const c=window.document.createElement('div');window.document.body.append(c);const root=createRoot(c);
 const click=async label=>{const b=[...c.querySelectorAll('button')].find(b=>b.textContent.trim()===label);assert.ok(b,label);assert.equal(b.disabled,false,label);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,20))})};
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,storageKind:'identity',securities:[{catalog:scope.catalog,instrument:scope.entity,symbol:'FIX',currency:'USD'}],request})));
  await change(c,'估值证券',scope.entity);await click('读取估值与机会');await click('读取本人冻结汇总');await change(c,'机会组合冻结汇总',source.summary_id);await click('读取所选证券的冻结组合来源');
  await change(c,'观察所用正式估值',publication.id);await change(c,'机会观察审阅依据','original review');
  await act(async()=>c.querySelector('[aria-label="确认人工机会条件"]').click());await click('预览人工机会观察条件');
  const originalPreview=c.querySelector('[aria-label="机会观察预览"]').textContent;
  const beforeCalls=calls.length;
  if(trigger==='edit')await change(c,'机会观察审阅依据','edited review retained after failure');
  else if(trigger==='switch summary')await change(c,'机会组合冻结汇总','8'.repeat(32));
  else await click(trigger==='reload summaries'?'读取本人冻结汇总':'读取所选证券的冻结组合来源');
  assert.equal(c.querySelector('[aria-label="机会观察预览"]')?.textContent,originalPreview,'cancel failure must retain the exact reviewed preview');
  assert.equal(c.querySelector('[aria-label="机会观察审阅依据"]').value,trigger==='edit'?'edited review retained after failure':'original review');
  assert.equal(c.querySelector('[aria-label="确认人工机会观察"]').checked,false);
  assert.match(c.textContent,/取消结果未确认/);
  assert.deepEqual(calls.slice(beforeCalls).map(o=>o.action),['valuation_observation_finish'],'a failed cancel must not read or replace the source');
  assert.equal(c.querySelector('[aria-label="机会组合冻结汇总"]').value,source.summary_id,'source selection stays on the original frozen summary');
  assert.match(c.textContent,new RegExp(`冻结组合来源：${source.summary_id}`));
  failCancel=false;await click('取消机会观察');
  assert.equal(c.querySelector('[aria-label="机会观察预览"]'),null);
  assert.equal(c.querySelector('[aria-label="机会观察审阅依据"]').value,trigger==='edit'?'edited review retained after failure':'original review');
  assert.equal(calls.filter(o=>o.action==='valuation_observation_finish').length,2);
 }finally{await act(async()=>root.unmount());c.remove()}
});

const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const publication={reference_fingerprint:'d'.repeat(64),id:'4'.repeat(32),version:1,frozen_candidate:{scope,currency:'USD'},calculation:{formula_version:'fixture',status:{status:'unknown',details:['missing quote']}}};
const evidence={reference_fingerprint:'e'.repeat(64),id:'5'.repeat(32),kind:'public_fact',scope,title:'本人归档价格来源',applicable_from_ms:1,applicable_to_ms:null};
const staleEvidence={...evidence,id:'a'.repeat(32),title:'过期来源',applicable_to_ms:1};
const source={summary_id:'6'.repeat(32),summary_fingerprint:'7'.repeat(64),as_of_ms:Date.now()-60000,report_currency:'USD'};
const previewReply=(token,observation)=>({valuation_observation_preview:{token,observation,report:{observation,valuation:{id:observation.valuation.id},thesis:{id:'b'.repeat(32)},status:'unknown',gates:[],input_fingerprint:'c'.repeat(64)}}});
test('ordinary observation uses its explicit price time without accessing a private portfolio',async()=>{
 const prepared=[];const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 try{
  await act(async()=>root.render(createElement(OpportunityObservationForm,{scope,publications:[publication],research:[{kind:'evidence',fact:evidence}],source:null,storageKind:'ordinary',disabled:false,onPrepare:async value=>prepared.push(value),onEdit:()=>{}})));
  assert.ok(container.querySelector('[aria-label="价格观察时点 UTC"]'));
  assert.equal(container.querySelector('[aria-label="含费税订单预算"]'),null);
  await change(container,'观察所用正式估值',publication.id);await change(container,'价格观察时点 UTC',new Date(Date.now()-120000).toISOString().slice(0,16));
  await change(container,'观察价格','9');await change(container,'价格公共事实证据',evidence.id);await change(container,'机会观察审阅依据','Price source reviewed; personal cash and holdings unavailable');
  await act(async()=>container.querySelector('[aria-label="确认人工机会条件"]').click());
  await act(async()=>{container.querySelector('button').click();for(let attempt=0;attempt<50&&!prepared.length;attempt++)await new Promise(resolve=>setTimeout(resolve,20))});
  assert.equal(prepared.length,1,container.textContent);assert.equal(prepared[0].price,'9');assert.equal(prepared[0].price_evidence.evidence_id,evidence.id);
  for(const key of ['investable_cash','portfolio_value','position_value','concentration_value','order_budget','minimum_cash_reserve','liquidity_capacity','position_limit','concentration_limit'])assert.equal(prepared[0][key],null,key);
  assert.equal(prepared[0].portfolio_source,undefined);
 }finally{await act(async()=>root.unmount());container.remove()}
});
test('ordinary page preserves a mismatched cancel and an unknown save until exact reread',async()=>{
 let observation=null,saved=null,wrongCancel=true,wrongRead=true,finishes=0;const calls=[],states=[];
 const request=async operation=>{
  calls.push(operation.action);
  if(operation.action==='valuation_view')return {valuation_view:{scope,publication_fingerprints:{[publication.id]:publication.reference_fingerprint},evidence_fingerprints:{[evidence.id]:evidence.reference_fingerprint},research:[{kind:'evidence',fact:evidence}],facts:[{kind:'publication',value:publication}],calculations:[],reports:saved?[{observation:wrongRead?{...saved,price:'999'}:saved,valuation:{id:publication.id},thesis:{id:'b'.repeat(32)},status:'unknown',gates:[],input_fingerprint:'c'.repeat(64)}]:[]}};
  if(operation.action==='valuation_observation_prepare'){observation=operation.observation;return previewReply('ordinary-token',observation)}
  if(operation.action==='valuation_observation_finish'){
   if(!operation.publish)return {valuation_observation_cancelled_token:wrongCancel?'wrong':'ordinary-token'};
   finishes++;saved=observation;throw Error('reply lost after ordinary commit');
  }
  throw Error(`Private operation forbidden: ${operation.action}`);
 };
 const c=window.document.createElement('div');window.document.body.append(c);const root=createRoot(c);
 const click=async label=>{const b=[...c.querySelectorAll('button')].find(b=>b.textContent.trim()===label);assert.ok(b,label);assert.equal(b.disabled,false,label);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,30))})};
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,storageKind:'ordinary',securities:[{catalog:scope.catalog,instrument:scope.entity,symbol:'FIX',currency:'USD'}],request,onDraftStateChange:s=>states.push(s)})));
  await change(c,'估值证券',scope.entity);await click('读取估值与机会');
  await change(c,'观察所用正式估值',publication.id);await change(c,'价格观察时点 UTC',new Date(Date.now()-120000).toISOString().slice(0,16));await change(c,'观察价格','9');await change(c,'价格公共事实证据',evidence.id);await change(c,'机会观察审阅依据','Keep price evidence and unknown cash');
  await act(async()=>c.querySelector('[aria-label="确认人工机会条件"]').click());await click('预览人工机会观察条件');
  await click('取消机会观察');assert.ok(c.querySelector('[aria-label="机会观察预览"]'));
  wrongCancel=false;await click('取消机会观察');assert.equal(c.querySelector('[aria-label="机会观察预览"]'),null);
  await click('预览人工机会观察条件');await act(async()=>c.querySelector('[aria-label="确认人工机会观察"]').click());await click('确认保存机会观察');
  assert.equal(finishes,1);assert.equal(states.at(-1).uncertain,true);
  await click('核对估值与机会保存状态');assert.equal(states.at(-1).uncertain,true);assert.equal(finishes,1);
  wrongRead=false;await click('核对估值与机会保存状态');assert.equal(states.at(-1).uncertain,false);assert.equal(c.querySelector('[aria-label="机会观察审阅依据"]').value,'');assert.equal(finishes,1);
  assert.ok(!calls.some(action=>action.includes('summary')||action.includes('portfolio')));
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('lost observation finish reply preserves inputs and exact reread clears only the originating form',async()=>{
 const states=[];let observation=null,report=null,wrong=false,finishes=0;
 const request=async operation=>{
  if(operation.action==='valuation_view')return {valuation_view:{scope,publication_fingerprints:{[publication.id]:publication.reference_fingerprint},evidence_fingerprints:{[evidence.id]:evidence.reference_fingerprint},research:[{kind:'evidence',fact:evidence}],facts:[{kind:'publication',value:publication}],calculations:[],reports:report?[{observation:wrong?{...report,assessment_reason:'wrong same ID'}:report,valuation:{id:publication.id},thesis:{id:'b'.repeat(32)},status:'unknown',gates:[],input_fingerprint:'c'.repeat(64)}]:[]}};
  if(operation.action==='summary_history')return {summary_history:[{id:source.summary_id,created_ms:source.as_of_ms}]};
  if(operation.action==='valuation_portfolio_source')return {valuation_portfolio_source:source};
  if(operation.action==='valuation_concentration_inventory')return {valuation_concentration_inventory:{positions:[]}};
  if(operation.action==='valuation_observation_from_summary_prepare'){observation={...operation.observation,portfolio_source:{summary_id:source.summary_id,summary_fingerprint:source.summary_fingerprint}};return previewReply('lost-reply',observation)}
  if(operation.action==='valuation_observation_finish'){finishes++;report=observation;wrong=true;throw Error('reply lost after commit')}
  throw Error(`unexpected ${operation.action}`);
 };
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 const click=async label=>{const button=[...container.querySelectorAll('button')].find(item=>item.textContent.trim()===label);assert.ok(button,label);assert.equal(button.disabled,false,label);await act(async()=>{button.click();await new Promise(resolve=>setTimeout(resolve,30))})};
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,securities:[{catalog:scope.catalog,instrument:scope.entity,symbol:'FIX',currency:'USD'}],request,onDraftStateChange:state=>states.push(state)})));
  await change(container,'估值证券',scope.entity);await click('读取估值与机会');await click('读取本人冻结汇总');await change(container,'机会组合冻结汇总',source.summary_id);await click('读取所选证券的冻结组合来源');
  await change(container,'估值保存理由','unrelated candidate draft');
  await change(container,'观察所用正式估值',publication.id);await change(container,'观察价格','90.5');await change(container,'价格公共事实证据',evidence.id);await change(container,'机会观察审阅依据','preserve until exact read');
  await act(async()=>container.querySelector('[aria-label="确认人工机会条件"]').click());await click('预览人工机会观察条件');
  assert.equal(container.querySelector('[aria-label="机会观察审阅依据"]').value,'preserve until exact read');
  await act(async()=>container.querySelector('[aria-label="确认人工机会观察"]').click());await click('确认保存机会观察');
  assert.equal(states.at(-1).uncertain,true);assert.equal(finishes,1);
  assert.equal(container.querySelector('[aria-label="机会观察审阅依据"]').value,'preserve until exact read');
  await click('核对估值与机会保存状态');assert.equal(states.at(-1).uncertain,true);assert.equal(finishes,1);
  wrong=false;await click('核对估值与机会保存状态');
  assert.equal(container.querySelector('[aria-label="机会观察审阅依据"]').value,'');
  assert.equal(container.querySelector('[aria-label="估值保存理由"]').value,'unrelated candidate draft');
  assert.equal(states.at(-1).uncertain,false);assert.equal(states.at(-1).dirty,true);assert.equal(finishes,1);
 }finally{await act(async()=>root.unmount());container.remove()}
});
async function change(container,label,value){const field=container.querySelector(`[aria-label="${label}"]`);assert.ok(field,label);await act(async()=>{const proto=field.tagName==='SELECT'?window.HTMLSelectElement.prototype:field.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(field,value);field.dispatchEvent(new window.Event(field.tagName==='SELECT'?'change':'input',{bubbles:true}))})}

test('normal opportunity form prepares an exact formal version and public price source without inventing portfolio amounts',async()=>{
 const prepared=[];let edits=0;const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 try{
  await act(async()=>root.render(createElement(OpportunityObservationForm,{scope,publications:[publication],research:[{kind:'evidence',fact:evidence},{kind:'evidence',fact:staleEvidence}],source,disabled:false,onPrepare:async value=>prepared.push(value),onEdit:()=>edits++})));
  assert.equal(container.querySelector('button').disabled,true);
  await change(container,'观察所用正式估值',publication.id);
  await change(container,'观察价格','90.5');
  assert.equal(container.querySelector(`[aria-label="价格公共事实证据"] option[value="${staleEvidence.id}"]`),null);
  await change(container,'价格公共事实证据',evidence.id);
  await change(container,'研究结论有效性','valid');
  await change(container,'证据质量','complete');
  await change(container,'含费税订单预算','100');
  await change(container,'机会观察审阅依据','已核对精确证券和来源，其他风险门禁保持未知');
  await act(async()=>container.querySelector('[aria-label="确认人工机会条件"]').click());
  assert.equal(container.querySelector('button').disabled,false);
  await act(async()=>{container.querySelector('button').click();for(let attempt=0;attempt<50&&!prepared.length;attempt++)await new Promise(resolve=>setTimeout(resolve,20))});
  assert.equal(prepared.length,1,container.textContent);
  assert.equal(prepared[0].valuation.id,publication.id);assert.equal(prepared[0].valuation.fingerprint,publication.reference_fingerprint);assert.equal(prepared[0].price_evidence.fingerprint,evidence.reference_fingerprint);
  assert.equal(prepared[0].price_evidence.evidence_id,evidence.id);
  assert.equal(prepared[0].price,'90.5');
  assert.equal(prepared[0].investable_cash,null);
  assert.equal(prepared[0].portfolio_value,null);
  assert.equal(prepared[0].latest_financials_processed,null);
  assert.ok(edits>0);
  await change(container,'含费税订单预算','120');
  assert.equal(container.querySelector('[aria-label="确认人工机会条件"]').checked,false);
  assert.equal(container.querySelector('button').disabled,true);
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('price without applicable public evidence and invalid limits fail before any preview request',async()=>{
 const draft={publicationId:publication.id,price:'90',evidenceId:'',thesisHealth:'unknown',evidenceQuality:'unknown',financials:'unknown',cooldown:'unknown',orderBudget:'',reserve:'',liquidity:'',positionLimit:'',concentrationLimit:'',validUntil:new Date(Date.now()+3600000).toISOString().slice(0,16),reason:'保持其他门禁未知'};
 await assert.rejects(createOpportunityObservation(draft,scope,[publication],[{kind:'evidence',fact:evidence}],source),/价格须选择/);
 await assert.rejects(createOpportunityObservation({...draft,evidenceId:evidence.id,positionLimit:'1.2'},scope,[publication],[{kind:'evidence',fact:evidence}],source),/仓位上限/);
 await assert.rejects(createOpportunityObservation({...draft,evidenceId:evidence.id},scope,[{...publication,reference_fingerprint:undefined}],[{kind:'evidence',fact:evidence}],source),/领域指纹回执缺失/);
 await assert.rejects(createOpportunityObservation({...draft,evidenceId:evidence.id},scope,[publication],[{kind:'evidence',fact:{...evidence,reference_fingerprint:undefined}}],source),/领域指纹回执缺失/);
 const withoutPrice=await createOpportunityObservation({...draft,price:'',evidenceId:evidence.id},scope,[publication],[{kind:'evidence',fact:evidence}],source);
 assert.equal(withoutPrice.price_evidence,null);
});

test('editing or switching a frozen summary cancels an old observation preview before another prepare',async()=>{
 const calls=[];const second={...source,summary_id:'8'.repeat(32),summary_fingerprint:'9'.repeat(64)};
 const security={catalog:scope.catalog,instrument:scope.entity,symbol:'FIX',name:'隔离证券',currency:'USD'};
 const request=async operation=>{
  calls.push(operation);
  if(operation.action==='valuation_view')return {valuation_view:{scope,publication_fingerprints:{[publication.id]:publication.reference_fingerprint},evidence_fingerprints:{[evidence.id]:evidence.reference_fingerprint},research:[{kind:'evidence',fact:evidence}],facts:[{kind:'publication',value:publication}],calculations:[],reports:[]}};
  if(operation.action==='summary_history')return {summary_history:[{id:source.summary_id,created_ms:source.as_of_ms},{id:second.summary_id,created_ms:second.as_of_ms}]};
  if(operation.action==='valuation_portfolio_source')return {valuation_portfolio_source:operation.summary_id===second.summary_id?second:source};
  if(operation.action==='valuation_concentration_inventory')return {valuation_concentration_inventory:{positions:[]}};
  if(operation.action==='valuation_observation_from_summary_prepare')return previewReply(`preview-${calls.filter(item=>item.action==='valuation_observation_from_summary_prepare').length}`,operation.observation);
  if(operation.action==='valuation_observation_finish')return {};
  throw Error(`unexpected ${operation.action}`);
 };
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 const click=async label=>{const button=[...container.querySelectorAll('button')].find(item=>item.textContent.trim()===label);assert.ok(button,label);await act(async()=>{button.click();await new Promise(resolve=>setTimeout(resolve,20))})};
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,securities:[security],request})));
  await change(container,'估值证券',scope.entity);await click('读取估值与机会');await click('读取本人冻结汇总');
  await change(container,'机会组合冻结汇总',source.summary_id);await click('读取所选证券的冻结组合来源');
  await change(container,'观察所用正式估值',publication.id);await change(container,'机会观察审阅依据','本人核对未知风险');
  await act(async()=>container.querySelector('[aria-label="确认人工机会条件"]').click());await click('预览人工机会观察条件');
  assert.ok(container.querySelector('[aria-label="机会观察预览"]'));
  await change(container,'机会观察审阅依据','重新审阅未知风险');
  assert.equal(container.querySelector('[aria-label="机会观察预览"]'),null);
  assert.ok(calls.some(item=>item.action==='valuation_observation_finish'&&item.token==='preview-1'&&item.publish===false));
  await act(async()=>container.querySelector('[aria-label="确认人工机会条件"]').click());await click('预览人工机会观察条件');
  await change(container,'机会组合冻结汇总',second.summary_id);
  assert.equal(container.querySelector('[aria-label="机会观察预览"]'),null);
  assert.ok(calls.some(item=>item.action==='valuation_observation_finish'&&item.token==='preview-2'&&item.publish===false));
  assert.equal(container.querySelector('[aria-label="确认人工机会条件"]').checked,false);
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('normal opportunity page sends the reviewed form through the frozen summary preview action',async()=>{
 const calls=[];const security={catalog:scope.catalog,instrument:scope.entity,symbol:'FIX',name:'隔离证券',currency:'USD'};
 const request=async operation=>{
  calls.push(operation);
  if(operation.action==='valuation_view')return {valuation_view:{scope,publication_fingerprints:{[publication.id]:publication.reference_fingerprint},evidence_fingerprints:{[evidence.id]:evidence.reference_fingerprint},research:[{kind:'evidence',fact:evidence}],facts:[{kind:'publication',value:publication}],calculations:[],reports:[]}};
  if(operation.action==='summary_history')return {summary_history:[{id:source.summary_id,created_ms:source.as_of_ms}]};
  if(operation.action==='valuation_portfolio_source')return {valuation_portfolio_source:source};
  if(operation.action==='valuation_concentration_inventory')return {valuation_concentration_inventory:{positions:[]}};
  if(operation.action==='valuation_observation_from_summary_prepare')return previewReply('preview-1',operation.observation);
  throw Error(`unexpected ${operation.action}`);
 };
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 const click=async label=>{const button=[...container.querySelectorAll('button')].find(item=>item.textContent.trim()===label);assert.ok(button,label);await act(async()=>{button.click();await new Promise(resolve=>setTimeout(resolve,20))})};
 try{
  await act(async()=>root.render(createElement(ValuationPanel,{readonly:false,securities:[security],request})));
  await change(container,'估值证券',scope.entity);
  await click('读取估值与机会');
  await click('读取本人冻结汇总');
  await change(container,'机会组合冻结汇总',source.summary_id);
  await click('读取所选证券的冻结组合来源');
  await change(container,'观察所用正式估值',publication.id);
  await change(container,'观察价格','90.5');
  await change(container,'价格公共事实证据',evidence.id);
  await change(container,'机会观察审阅依据','人工核对，未知项保持未知');
  await act(async()=>container.querySelector('[aria-label="确认人工机会条件"]').click());
  await click('预览人工机会观察条件');
  const sent=calls.find(item=>item.action==='valuation_observation_from_summary_prepare');
  assert.equal(sent?.summary_id,source.summary_id);
  assert.equal(sent?.observation.price,'90.5');
  assert.equal(sent?.observation.investable_cash,null);
  assert.ok(container.querySelector('[aria-label="机会观察预览"]'));
 }finally{await act(async()=>root.unmount());container.remove()}
});
