import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://reminder-recovery.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
after(async()=>{await server.close();await window.happyDOM.close()});
const cases=[
 {name:'decision',component:'DecisionDuePanel',viewAction:'typed_decision_view',viewKey:'typed_decision_view',handlingKey:'decision_alert_handling',action:'decision_alert',idFields:{decision_id:'decision-1'},
  view:{decisions:[{id:'decision-1',root:'root-1',version:1,draft:{body:{title:'合成待核决定',stage:'decision',validation_ms:100}}}],links:[],summaries:[],coverage:[]},
  reason:'决定关闭原因 decision-1',close:'关闭决定提醒 decision-1',reopen:'恢复决定提醒 decision-1',refresh:'重新读取计划与决定验证日期',open:'打开决定版本 decision-1',openProp:'onOpenDecision',openTarget:'decision-1'},
 {name:'review',component:'ReviewDuePanel',viewAction:'investment_review_view',viewKey:'investment_review_view',handlingKey:'review_alert_handling',action:'review_alert',idFields:{review_id:'review-1',action_id:'action-1'},
  view:{history:[{id:'review-1',root:'review-root',version:1,draft:{body:{title:'合成原复盘',actions:[{id:'action-1',text:'合成到期行动',due_ms:100,state:'planned'}]}}}],returns:[]},
  reason:'关闭原因 review-1:action-1',close:'关闭提醒 review-1:action-1',reopen:'恢复提醒 review-1:action-1',refresh:'重新读取到期行动',open:'打开复盘 review-1',openProp:'onOpenReview',openTarget:'review-1'},
 {name:'sell',component:'SellFollowupDuePanel',viewAction:'sell_followup_view',viewKey:'sell_followup_view',handlingKey:'sell_alert_handling',action:'sell_alert',idFields:{candidate_id:'candidate-1'},
  view:{now_ms:100,plans:[],reports:[],cancellations:[],plan_states:[{plan_id:'plan-1',status:'active'}],candidates:[{id:'candidate-1',plan_id:'plan-1',due:{months:1,due_ms:100,local_date:'2026-09-25'},status:'due',report_id:null,anchor_active:false}]},
  reason:'卖后关闭原因 candidate-1',close:'关闭卖后提醒 candidate-1',reopen:'恢复卖后提醒 candidate-1',refresh:'重新读取卖后到期候选',open:'打开卖后候选 candidate-1',openProp:'onOpenCandidate',openTarget:'candidate-1'},
];
async function click(c,label){const button=c.querySelector(`[aria-label="${label}"]`)??[...c.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(button,label);assert.equal(button.disabled,false,label);await act(async()=>{button.click();await new Promise(r=>setTimeout(r,15))})}
async function reason(c,label){const input=c.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'保留原事项，仅关闭提醒');input.dispatchEvent(new Event('input',{bubbles:true}))})}
for(const spec of cases)for(const committed of [true,false])test(`${spec.name} lost ${committed?'committed':'uncommitted'} handling blocks repeat until explicit history read, retains reason and restores reminder`,async()=>{
 const { [spec.component]:Component }=await server.ssrLoadModule(`/src/${spec.component}.tsx`);
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),opened=[],writes=[],original=structuredClone(spec.view);let handling=[],lost=true,readFailure=false;
 const request=async op=>{
  if(op.action===spec.viewAction)return {[spec.viewKey]:structuredClone(original)};
  if(op.action===spec.action+'_view'){if(readFailure)throw Error('synthetic history unavailable');return {[spec.handlingKey]:structuredClone(handling)}}
  assert.equal(op.action,spec.action+'_handle');writes.push(op);
  if(!lost||committed)handling.push({id:'handling-'+writes.length,...spec.idFields,choice:op.choice,handled_ms:1000+writes.length,snoozed_until_ms:op.snoozed_until_ms,reason:op.reason});
  if(lost)throw Error('synthetic response lost');return {[spec.handlingKey]:structuredClone(handling)};
 };
 try{
  await act(async()=>root.render(h(Component,{request,[spec.openProp]:id=>opened.push(id)})));await reason(c,spec.reason);await click(c,spec.close);
  const close=c.querySelector(`[aria-label="${spec.close}"]`);assert.ok(close);assert.equal(close.disabled,true,'unknown handling must not be sent again');assert.match(c.textContent,/尚未确定|待核对/);
  await act(async()=>close.click());assert.equal(writes.length,1);assert.equal(c.querySelector(`[aria-label="${spec.reason}"]`).value,'保留原事项，仅关闭提醒');
  await click(c,spec.open);assert.deepEqual(opened,[spec.openTarget]);
  readFailure=true;await click(c,spec.refresh);assert.equal(writes.length,1);assert.match(c.textContent,/synthetic history unavailable/);
  readFailure=false;lost=false;await click(c,spec.refresh);
  if(!committed){assert.equal(c.querySelector(`[aria-label="${spec.reason}"]`).value,'保留原事项，仅关闭提醒');await click(c,spec.close)}
  await click(c,spec.reopen);assert.equal(handling.at(-1).choice,'reopen');assert.equal(c.querySelector(`[aria-label="${spec.close}"]`).disabled,false);assert.deepEqual(spec.view,original,'reminder handling cannot change the original decision/review/sell source');
 }finally{await act(async()=>root.unmount());c.remove()}
});
