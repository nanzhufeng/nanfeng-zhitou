import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
const {WorkspacePanel}=await server.ssrLoadModule('/src/WorkspacePanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

test('all four journal forms register independently, retain hidden drafts and guard research replacement',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let dirty=false,writes=0;
 const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
 const request=async o=>{
  if(o.action==='typed_decision_view')return {accounts:[],typed_decision_view:{decisions:[],links:[],summaries:[],coverage:[]}};
  if(o.action==='investment_review_view')return {investment_review_view:{returns:[],history:[]}};
  if(o.action==='meeting_view')return {meeting_view:{now_ms:100,plans:[],plan_states:[],cancellations:[],archives:[],selection:null}};
  if(o.action==='sell_followup_view')return {sell_followup_view:{now_ms:100,plans:[],plan_states:[],cancellations:[],reports:[],candidates:[]}};
  if(o.action==='research_view')return {research_view:{scope,facts:[],questions:[],evidence_fingerprints:{},report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[]}}};
  writes++;throw Error('unexpected write '+o.action);
 };
 const props={readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'G04'}],request,onDraftChange:value=>{dirty=value}};
 const render=active=>act(async()=>root.render(h(WorkspacePanel,{active},h(ResearchPanel,props))));
 const click=async label=>act(async()=>{const b=[...c.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false);b.click()});
 const change=async(e,value)=>act(async()=>{assert.ok(e);const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))});
 try{
  await render(true);assert.equal(dirty,false,'untouched defaults do not prompt');
  for(const label of ['读取决定与执行关联','读取复盘与收益来源','读取会议日历','读取卖后跟踪'])await click(label);
  assert.equal(dirty,false,'read-only navigation does not create drafts');
  const labels=['决定标题','复盘标题','会议计划名称'];
  const sell=c.querySelector('[aria-label="跟踪原卖出理由"]');assert.ok(sell);
  const inputs=[...labels.map(label=>c.querySelector(`[aria-label="${label}"]`)),sell];
  for(let i=0;i<inputs.length;i++){
   await change(inputs[i],'独立草稿'+i);assert.equal(dirty,true,`form ${i} registers`);
   await render(false);await render(true);assert.equal(inputs[i].value,'独立草稿'+i);assert.equal(dirty,true);
   await change(c.querySelector('[aria-label="研究证券"]'),scope.entity);
   assert.ok(c.querySelector('[aria-label="研究草稿替换确认"]'),'journal input protects context switch');
   await click('继续编辑当前研究');assert.equal(inputs[i].value,'独立草稿'+i);
   await change(inputs[i],'');assert.equal(dirty,false,'only the edited form clears its registration');
  }
  await change(inputs[0],'决定保留');await change(inputs[1],'复盘保留');await change(inputs[0],'');assert.equal(dirty,true,'other form remains dirty');
  await change(inputs[1],'');assert.equal(dirty,false);assert.equal(writes,0);
  await change(inputs[2],'注销前保留');await act(async()=>root.unmount());assert.equal(dirty,false,'identity unmount revokes registrations');
 }finally{await act(async()=>root.unmount());c.remove()}
});
