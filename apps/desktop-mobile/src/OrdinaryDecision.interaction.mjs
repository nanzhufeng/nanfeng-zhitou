import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
const {JournalDraftContext}=await server.ssrLoadModule('/src/JournalDraftState.tsx');
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:el.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);el.dispatchEvent(new window.Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
function visible(e){if(e.closest('[hidden]'))return false;for(let p=e.parentElement;p;p=p.parentElement)if(p.tagName==='DETAILS'&&!p.open&&!p.querySelector('summary')?.contains(e))return false;return true;}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>visible(el)&&el.textContent.replaceAll('›','').trim()===text);assert.ok(el,text);assert.equal(el.disabled,false);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,10))})}
async function check(c,label){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);assert.equal(visible(el),true,label);await act(async()=>el.click())}

test('public exact observation becomes a human decision; wrong cancellation keeps preview and lost save reconciles the original frozen record',async()=>{
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);
 const d=actual.preview.typed_decision_preview.draft,source=actual.preview.typed_decision_preview.sources;
 const security=actual.boot.securities[0];let persisted=false,cancelMode='wrong',state;const calls=[];
 const request=async o=>{
  calls.push(o.action);
  if(o.action==='valuation_view')return actual.references;
  if(o.action==='typed_decision_view')return persisted?actual.reopened:{typed_decision_view:{decisions:[],links:[],summaries:[],coverage:[]}};
  if(o.action==='typed_decision_prepare'){assert.deepEqual(o.draft,d);return actual.preview}
  if(o.action==='typed_decision_finish'){
   assert.equal(o.token,actual.preview.typed_decision_preview.token);
   if(!o.publish)return {typed_decision_cancelled_token:cancelMode==='wrong'?'wrong':o.token};
   assert.equal(o.confirmed,true);persisted=true;throw Error('synthetic lost reply after actual frozen save');
  }
  throw Error('unexpected public action '+o.action);
 };
 const now=Date.now;Date.now=()=>600095;
 try{
  await act(async()=>root.render(h(JournalDraftContext.Provider,{value:(_id,value)=>{state=value}},h(TypedDecisionPanel,{journalTask:'edit',storageKind:'ordinary',readonly:false,securities:[security],request,journal:true,seed:{kind:'opportunity',catalog:d.catalog,instrument:d.instrument,publicationId:d.valuation_ids[0],observationId:d.opportunity_id}}))));
  await click(host,'引用此机会建立决定草稿');
  assert.equal(host.querySelector('[aria-label="决定账户"]'),null);assert.equal(host.querySelector('[aria-label="决定上市线"]'),null);
  await change(host,'投资动作',d.body.action);
  for(const [key,label] of [['title','决定标题'],['missing_values','计划量值缺失或不适用说明'],['reason','决定理由'],['assumptions','核心假设'],['risks','最大风险'],['invalidation','逻辑失效条件'],['alternatives','替代方案'],['opportunity_cost','机会成本'],['validation_metric','未来验证指标'],['revision_reason','本版决定记录原因']])await change(host,label,d.body[key]);
  await change(host,'决定验证日期','1970-01-02');
  await act(async()=>[...host.querySelectorAll('summary')].find(e=>visible(e)&&e.textContent.startsWith('引用正式研究')).click());
  await check(host,`决定引用研究 ${d.research_ids[0]}`);
  const prepare=[...host.querySelectorAll('button')].find(e=>visible(e)&&e.textContent==='预览投资日志');prepare.focus();host.scrollTop=246;
  await click(host,'预览投资日志');assert.equal(host.scrollTop,0);assert.equal(visible(host.querySelector('.decision-editor')),false);
  assert.ok(host.textContent.includes('私人账户现金、持仓、成本与上市线未读取'));
  assert.ok(host.textContent.includes(source.opportunity.status));
  await click(host,'取消决定预览');
  assert.ok(host.querySelector('[aria-label="类型化决定预览"]'),'wrong token must preserve preview');
  cancelMode='correct';await click(host,'取消决定预览');assert.equal(host.querySelector('[aria-label="类型化决定预览"]'),null);assert.equal(persisted,false);assert.equal(host.scrollTop,246);assert.equal(document.activeElement===prepare,true);assert.equal(host.querySelector('[aria-label="决定标题"]').value,d.body.title);
  await click(host,'预览投资日志');await check(host,'确认投资日志');await click(host,'确认保存投资决定');
  assert.equal(state.uncertain,true);assert.equal(host.querySelector('[aria-label="决定标题"]').value,d.body.title);
  await click(host,'核对决定保存状态');assert.equal(state.uncertain,false);assert.ok(host.textContent.includes(actual.saved.typed_decision_frozen.id));
  assert.equal(calls.filter(x=>x==='typed_decision_finish').length,3);assert.equal(calls.some(x=>x==='typed_decision_listings'||x==='execution_link_choices'),false);
 }finally{Date.now=now;await act(async()=>root.unmount());host.remove()}
});

test('normal guest valuation hands the exact observation to the public journal and unknown save reaches window-close recovery',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let closeRequested,unknown=false,prevented=false;
 const security=actual.preview.typed_decision_preview.sources.ordinary.security,d=actual.draft;
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='ordinary_backup_action'){assert.deepEqual(args.request,{action:'status',namespace:'guest'});return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:[],source_blocked:false};}
  if(command==='build_capabilities')return {platform:'android',assetAccess:true};
  if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');const op=args.request.operation;
  if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};
  if(op.action==='valuation_view')return actual.references;
  if(op.action==='typed_decision_view'){if(unknown)throw Error('synthetic uncertain transport');return {typed_decision_view:{decisions:[],links:[],summaries:[],coverage:[]}};}
  if(op.action==='typed_decision_prepare')return actual.preview;
  if(op.action==='typed_decision_finish'){unknown=true;throw Error('synthetic lost confirmation reply');}
  throw Error('Unexpected ordinary action '+op.action);
 }};
 const props={guest:true,profile:{username:'guest',email:'',device_id:'',verified_ms:0},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:false,windowLifecycle:{onCloseRequested:async callback=>{closeRequested=callback;return()=>{};},destroy:async()=>{throw Error('Must not destroy unknown decision');}}};
 try{
  await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,30));});
  await act(async()=>host.querySelector('.mobile-bottom-nav [aria-label="研究"]').click());await click(host,'估值');
  const valuation=host.querySelector('[aria-label="普通本地估值"]');await click(valuation,'切换公司');await change(valuation,'估值证券',d.instrument);await click(valuation,'读取估值与机会');await click(host,'机会观察');
  const row=[...host.querySelectorAll('.opportunity-index-row')].find(visible);assert.ok(row);await act(async()=>row.click());await click(host,'查看版本与后续处理');
  const handoff=valuation.querySelector(`[aria-label="以机会观察 ${d.opportunity_id} 建立决定"]`);assert.ok(handoff);assert.equal(visible(handoff),true);await act(async()=>handoff.click());
  const journal=host.querySelector('[aria-label="普通投资日志"]');assert.ok(journal);await click(journal,'引用此机会建立决定草稿');
  assert.equal(journal.querySelector('[aria-label="决定证券"]').value,d.instrument);
  await click(journal,'预览投资日志');await check(journal,'确认投资日志');await click(journal,'确认保存投资决定');
  assert.match(journal.textContent,/决定确认结果未取得回执/);
  await act(async()=>closeRequested({preventDefault(){prevented=true;}}));assert.equal(prevented,true);
  assert.ok([...host.querySelectorAll('button')].some(b=>b.textContent==='返回核对回执'));
  await click(host,'返回核对回执');assert.ok([...journal.querySelectorAll('button')].some(b=>b.textContent==='核对决定保存状态'));
  assert.equal(journal.querySelector('[aria-label="决定证券"]').value,d.instrument,'return keeps the original mounted draft');
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});

