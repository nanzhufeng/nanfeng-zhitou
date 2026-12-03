import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
const {SellFollowupPanel}=await server.ssrLoadModule('/src/SellFollowupPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const account={id:'account',label:'合成账户',currency:'USD'};
const security={instrument:'instrument',catalog:'catalog',symbol:'G04'};
const listing={id:'listing',revision:1,instrument:security.instrument,currency:'USD',venue:'XNAS',timezone:'America/New_York'};
const sources={financial:{query:{at_ms:100,known_ms:100,market_offset:0,market_max_age:86400000,fx_max_age:86400000},rows:[]},listing,position:null,trades:[],research:[],valuations:[],fingerprint:'synthetic'};
function controls(c){return {
 click:label=>act(async()=>{const b=[...c.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false);assert.ok(!b.closest('fieldset')?.disabled);b.click()}),
 change:(label,value)=>act(async()=>{const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))}),
 check:label=>act(async()=>{const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);e.click()})
}}

for(const mode of ['wrong-content','known-id-missing','burst-lost'])test(`decision ${mode}: clears only after a normal exact read and preserves known save receipts`,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const {click,change,check}=controls(c);
 let preview,saved,reads=0,writes=0,wrong=mode==='wrong-content',missing=mode==='known-id-missing';
 const request=async o=>{
  if(o.action==='typed_decision_view'){reads++;return {accounts:[account],typed_decision_view:{decisions:saved&&!missing?[wrong?{...saved,draft:{...saved.draft,body:{...saved.draft.body,title:'同ID错误内容'}}}:saved]:[],links:[],summaries:[],coverage:[]}}}
  if(o.action==='typed_decision_listings')return {accounts:[account],typed_decision_listings:[listing]};
  if(o.action==='typed_decision_prepare'){preview={token:'decision-token',prepared_ms:100,draft:o.draft,sources};return {accounts:[account],typed_decision_preview:preview}}
  if(o.action==='typed_decision_finish'&&o.publish){writes++;saved={id:'decision-exact',root:'decision-exact',version:1,created_ms:101,author:'human',draft:preview.draft,sources};if(mode==='burst-lost')throw Error('synthetic lost reply after commit');return {accounts:[account],typed_decision_frozen:saved,typed_decision_view:{decisions:[saved],links:[],summaries:[],coverage:[]}}}
  throw Error(o.action);
 };
 try{
  await act(async()=>root.render(h(TypedDecisionPanel,{readonly:false,securities:[security],request})));
  await click('读取决定与执行关联');await change('决定账户',account.id);await change('决定证券',security.instrument);await change('决定上市线','listing:1');await change('决定标题','本次合成决定');await change('快照UTC时差小时','0');
  await click('预览投资日志');await check('确认投资日志');
  if(mode==='burst-lost'){const save=[...c.querySelectorAll('button')].find(b=>b.textContent==='确认保存投资决定');await act(async()=>{save.click();save.click()})}else await click('确认保存投资决定');
  assert.equal(writes,1,'one human confirmation must dispatch only once, including when its reply is lost');if(mode!=='burst-lost')assert.ok(reads>=2,'save performs an independent normal read');assert.equal(c.querySelector('[aria-label="决定标题"]').value,'本次合成决定');assert.equal(c.querySelector('[aria-label="决定标题"]').closest('fieldset').disabled,true);
  if(mode==='burst-lost'){wrong=true;await click('核对决定保存状态');assert.equal(c.querySelector('[aria-label="决定标题"]').closest('fieldset').disabled,true,'a same-source record with mismatched content is unresolved, not proof of absence');wrong=false;await click('核对决定保存状态');assert.equal(writes,1);assert.equal(c.querySelector('[aria-label="决定标题"]').value,'');return}
  await click('核对决定保存状态');assert.equal(c.querySelector('[aria-label="决定标题"]').value,'本次合成决定');assert.equal(c.querySelector('[aria-label="决定标题"]').closest('fieldset').disabled,true);
  wrong=false;missing=false;await click('核对决定保存状态');assert.equal(writes,1);assert.equal(c.querySelector('[aria-label="决定标题"]').value,'');
 }finally{await act(async()=>root.unmount());c.remove()}
});

test('a committed sell plan with a lost response retains its draft and reconciles without a second write',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const {click,change,check}=controls(c);
 const body={title:'合成卖出决定',stage:'decision',action:'sell',currency:'USD',listing:'listing',listing_revision:1,validation_ms:200,confidence:50};
 const decision={id:'sell-decision',root:'sell-decision',version:1,created_ms:100,author:'human',draft:{account:'account',body},sources};
 const source={decision,links:[],prefix:{known_ms:100,decisions:'d',links:'l',trades:'t'}};
 let preview,saved,writes=0;
 const sellView=()=>({now_ms:200,plans:saved?[saved]:[],plan_states:[],cancellations:[],reports:[],candidates:[]});
 const request=async o=>{
  if(o.action==='sell_followup_view')return {sell_followup_view:sellView()};
  if(o.action==='typed_decision_view')return {typed_decision_view:{decisions:[decision],links:[],summaries:[{decision_id:decision.id,current_trade_ids:['trade']}],coverage:[]}};
  if(o.action==='sell_plan_prepare'){preview={token:'sell-token',prepared_ms:100,prepared:{kind:'plan',value:{draft:o.draft,source,dues:[]}}};return {sell_followup_preview:preview}}
  if(o.action==='sell_followup_finish'&&o.publish){writes++;saved={id:'sell-exact',created_ms:101,algorithm:'synthetic',draft:preview.prepared.value.draft,source,dues:[]};throw Error('synthetic lost reply after commit')}
  throw Error(o.action);
 };
 try{
  await act(async()=>root.render(h(SellFollowupPanel,{readonly:false,request})));
  await click('读取卖后跟踪');await click('读取卖出决定与关联');await change('跟踪卖出决定',decision.id);await change('跟踪规范卖出','trade');await change('跟踪原卖出理由','原计划理由');await change('跟踪固定时差','0');await click('预览卖后计划');await check('确认卖后跟踪');
  const save=[...c.querySelectorAll('button')].find(b=>b.textContent.includes('确认保存')&&b.closest('[aria-label="卖后跟踪预览"]'));assert.ok(save);
  await act(async()=>save.click());assert.equal(writes,1);assert.equal(c.querySelector('[aria-label="跟踪原卖出理由"]').value,'原计划理由');assert.equal(c.querySelector('[aria-label="跟踪原卖出理由"]').closest('fieldset').disabled,true);
  await click('核对卖后保存状态');assert.equal(writes,1);assert.equal(c.querySelector('[aria-label="跟踪原卖出理由"]').value,'');
 }finally{await act(async()=>root.unmount());c.remove()}
});
