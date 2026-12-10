import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {SessionNotificationControl,validMeetingCue,validDecisionCue,validReviewCue,validSellCue}=await server.ssrLoadModule('/src/SessionNotificationControl.tsx');
const {resolveSellNotification}=await server.ssrLoadModule('/src/sellNotificationTarget.ts');
const {resolveReviewNotification}=await server.ssrLoadModule('/src/reviewNotificationTarget.ts');
const {resolveDecisionNotification}=await server.ssrLoadModule('/src/decisionNotificationTarget.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const receipt=(enabled=false)=>({enabled,session_only:true,authorized_ms:1,permission:'allowed',error:null,deliveries:[],maximum_deliveries:32,content:'generic_only'});

test('Android notification consent names the actual platform and unknown probe permits verified stop before reauthorization',async()=>{
 const host=document.createElement('div'),root=createRoot(host);const calls=[];
 let current={...receipt(),platform:'android',permission:'unknown',registration_probe:{status:'attempted',failed:null,activated:false}};
 const request=async operation=>{calls.push(operation);if(operation.action==='watch_notification_control')current={...current,registration_probe:{status:'removed',failed:null,activated:false}};return {watch_scheduler:{owner:'owner',notifications:current}}};
 try{
  await act(async()=>root.render(h(SessionNotificationControl,{owner:'owner',platform:'android',request})));
  assert.ok(host.querySelector('[aria-label="本次会话Android通知"]'));assert.doesNotMatch(host.textContent,/Windows|开始菜单/);
  const button=text=>[...host.querySelectorAll('button')].find(b=>b.textContent===text);
  await act(async()=>button('读取通知状态').click());assert.equal(button('启用本次会话Android通知').disabled,true);
  assert.equal(button('停止本次会话Android通知').disabled,false);
  await act(async()=>button('停止本次会话Android通知').click());
  assert.deepEqual(calls[1],{action:'watch_notification_control',enabled:false,confirmed:false});
  assert.equal(button('停止本次会话Android通知').disabled,true);
  current=receipt();await act(async()=>button('读取通知状态').click());assert.match(host.textContent,/Android通知平台回执无法核实/);
 }finally{await act(async()=>root.unmount())}
});

test('sell notification rechecks original active plan candidate due report and handling cycle without anchor gate',async()=>{
 const cue={plan_id:'1'.repeat(32),candidate_id:'2'.repeat(32),cycle_id:'2'.repeat(32),months:1,due_ms:500};
 assert.equal(validSellCue(cue),true);
 for(const bad of [{...cue,months:2},{...cue,due_ms:-1},{...cue,candidate_id:'a'.repeat(64)}])assert.equal(validSellCue(bad),false);
 const candidate={id:cue.candidate_id,plan_id:cue.plan_id,due:{months:1,due_ms:500},status:'due',report_id:null,anchor_active:false};
 const state={plan_id:cue.plan_id,status:'active'};let handling=[],calls=[];
 const request=async o=>{calls.push(o.action);return o.action==='sell_followup_view'?{sell_followup_view:{candidates:[candidate],plan_states:[state]}}:{sell_alert_handling:handling}};
 assert.equal(await resolveSellNotification(cue,request,()=>500),candidate.id);
 assert.deepEqual(calls,['sell_followup_view','sell_alert_view']);
 for(const status of ['superseded','cancelled']){state.status=status;assert.equal(await resolveSellNotification(cue,request,()=>600),null)}state.status='active';
 candidate.report_id='3'.repeat(32);assert.equal(await resolveSellNotification(cue,request,()=>600),null);candidate.report_id=null;
 assert.equal(await resolveSellNotification({...cue,due_ms:501},request,()=>600),null);
 assert.equal(await resolveSellNotification({...cue,months:3},request,()=>600),null);
 assert.equal(await resolveSellNotification(cue,request,()=>499),null);
 handling=[{id:'4'.repeat(32),candidate_id:candidate.id,choice:'snooze',snoozed_until_ms:700}];
 assert.equal(await resolveSellNotification(cue,request,()=>701),null);
 const wake={...cue,cycle_id:handling[0].id};assert.equal(await resolveSellNotification(wake,request,()=>699),null);assert.equal(await resolveSellNotification(wake,request,()=>700),candidate.id);
 for(const choice of ['acknowledge','close']){handling[0].choice=choice;assert.equal(await resolveSellNotification(wake,request,()=>701),null)}
 handling[0].choice='reopen';assert.equal(await resolveSellNotification(wake,request,()=>701),candidate.id);
 handling=undefined;assert.equal(await resolveSellNotification(cue,request,()=>701),null);
});

test('sell scope requires separate consent and rejects mixed business receipts',async()=>{
 const cue={plan_id:'1'.repeat(32),candidate_id:'2'.repeat(32),cycle_id:'2'.repeat(32),months:1,due_ms:500};
 const delivery={notification_id:'sell:1:2:2',job_id:'',run_id:'',completion_id:'',sell:cue,status:'submitted',failed:null,activated:false,history:'present'};
 const host=document.createElement('div'),root=createRoot(host),calls=[];let ambiguous=false;
 const request=async o=>{calls.push(o);const enabled=o.enabled===true;return {watch_scheduler:{owner:'owner',notifications:{...receipt(enabled),sell_due:enabled,deliveries:enabled?[delivery]:ambiguous?[{...delivery,review:{review_id:'3'.repeat(32),action_id:'4'.repeat(32),cycle_id:'4'.repeat(32),due_ms:0}}]:[]}}}};
 const button=text=>[...host.querySelectorAll('button')].find(b=>b.textContent===text);
 try{
  await act(async()=>root.render(h(SessionNotificationControl,{owner:'owner',request})));
  assert.equal(host.querySelector('[aria-label="包含卖后到期通知"]').checked,false);
  await act(async()=>button('读取通知状态').click());
  await act(async()=>host.querySelector('[aria-label="包含卖后到期通知"]').click());
  assert.equal(button('启用本次会话Windows通知').disabled,true);
  await act(async()=>host.querySelector('[aria-label="授权本次会话Windows通知"]').click());
  await act(async()=>button('启用本次会话Windows通知').click());
  assert.deepEqual(calls.at(-1),{action:'watch_notification_control',enabled:true,confirmed:true,sell_due:true});
  assert.match(host.querySelector(".session-enabled-topics").textContent,/卖后到期/);assert.match(host.textContent,/卖后计划/);
  ambiguous=true;await act(async()=>button('读取通知状态').click());assert.match(host.textContent,/身份或字段无法核实/);
 }finally{await act(async()=>root.unmount())}
});

test('review action notification validates zero due latest root exact action and original handling cycle',async()=>{
 const cue={review_id:'1'.repeat(32),action_id:'2'.repeat(32),cycle_id:'2'.repeat(32),due_ms:0};
 assert.equal(validReviewCue(cue),true);
 for(const bad of [{...cue,due_ms:-1},{...cue,action_id:''},{...cue,cycle_id:'a'.repeat(64)}])assert.equal(validReviewCue(bad),false);
 const review={id:cue.review_id,root:'3'.repeat(32),version:1,draft:{body:{actions:[{id:cue.action_id,due_ms:0,state:'planned'}]}}};
 let history=[review],handling=[],calls=[];
 const request=async o=>{calls.push(o.action);return o.action==='investment_review_view'?{investment_review_view:{history}}:{review_alert_handling:handling}};
 assert.equal(await resolveReviewNotification(cue,request,()=>0),review.id);
 assert.deepEqual(calls,['investment_review_view','review_alert_view']);
 history=[review,{...review,id:'4'.repeat(32),version:2}];assert.equal(await resolveReviewNotification(cue,request,()=>600),null);history=[review];
 for(const state of ['completed','abandoned']){review.draft.body.actions[0].state=state;assert.equal(await resolveReviewNotification(cue,request,()=>600),null)}review.draft.body.actions[0].state='planned';
 assert.equal(await resolveReviewNotification({...cue,due_ms:1},request,()=>600),null);
 handling=[{id:'5'.repeat(32),review_id:review.id,action_id:cue.action_id,choice:'snooze',snoozed_until_ms:700}];
 assert.equal(await resolveReviewNotification(cue,request,()=>701),null);
 const wake={...cue,cycle_id:handling[0].id};assert.equal(await resolveReviewNotification(wake,request,()=>699),null);assert.equal(await resolveReviewNotification(wake,request,()=>700),review.id);
 for(const choice of ['acknowledge','close']){handling[0].choice=choice;assert.equal(await resolveReviewNotification(wake,request,()=>701),null)}
 handling[0].choice='reopen';assert.equal(await resolveReviewNotification(wake,request,()=>701),review.id);
 handling=undefined;assert.equal(await resolveReviewNotification(cue,request,()=>701),null);
});

test('review scope requires separate consent and ambiguous mixed business receipts fail closed',async()=>{
 const cue={review_id:'1'.repeat(32),action_id:'2'.repeat(32),cycle_id:'2'.repeat(32),due_ms:0};
 const delivery={notification_id:'review:1:2:2',job_id:'',run_id:'',completion_id:'',review:cue,status:'submitted',failed:null,activated:false,history:'present'};
 const host=document.createElement('div'),root=createRoot(host),calls=[];let ambiguous=false;
 const request=async o=>{calls.push(o);const enabled=o.enabled===true;return {watch_scheduler:{owner:'owner',notifications:{...receipt(enabled),review_due:enabled,deliveries:enabled?[delivery]:ambiguous?[{...delivery,decision:{decision_id:'4'.repeat(32),cycle_id:'4'.repeat(32),due_ms:500}}]:[]}}}};
 const button=text=>[...host.querySelectorAll('button')].find(b=>b.textContent===text);
 try{
  await act(async()=>root.render(h(SessionNotificationControl,{owner:'owner',request})));
  assert.equal(host.querySelector('[aria-label="包含复盘行动到期通知"]').checked,false);
  await act(async()=>button('读取通知状态').click());
  await act(async()=>host.querySelector('[aria-label="包含复盘行动到期通知"]').click());
  assert.equal(button('启用本次会话Windows通知').disabled,true);
  await act(async()=>host.querySelector('[aria-label="授权本次会话Windows通知"]').click());
  await act(async()=>button('启用本次会话Windows通知').click());
  assert.deepEqual(calls.at(-1),{action:'watch_notification_control',enabled:true,confirmed:true,review_due:true});
  assert.match(host.querySelector(".session-enabled-topics").textContent,/复盘行动到期/);assert.match(host.textContent,/复盘版本/);assert.match(host.textContent,/当前系统历史存在/);
  ambiguous=true;await act(async()=>button('读取通知状态').click());assert.match(host.textContent,/身份或字段无法核实/);
 }finally{await act(async()=>root.unmount())}
});
test('decision scope is explicit and mixed receipts reject ambiguous or fabricated business identity',async()=>{
 const cue={decision_id:'4'.repeat(32),cycle_id:'5'.repeat(32),due_ms:500};
 assert.equal(validDecisionCue(cue),true);assert.equal(validDecisionCue({...cue,decision_id:'4'.repeat(64)}),false);
 const host=document.createElement('div'),root=createRoot(host),calls=[];
 const meeting={plan_id:'1'.repeat(32),candidate_id:'2'.repeat(32),cycle_id:'3'.repeat(32),index:0,due_ms:400};
 const delivery={notification_id:'decision:4:5',job_id:'',run_id:'',completion_id:'',decision:cue,status:'submitted',failed:null,activated:false,history:'present'};
 let ambiguous=false;
 const request=async o=>{calls.push(o);const enabled=o.enabled===true;return {watch_scheduler:{owner:'owner',notifications:{...receipt(enabled),decision_due:enabled,meeting_due:enabled,deliveries:enabled?[delivery,{...delivery,decision:null,meeting,notification_id:'meeting:1:2:3'}]:ambiguous?[{...delivery,meeting}]:[]}}}};
 const button=text=>[...host.querySelectorAll('button')].find(b=>b.textContent===text);
 try{
  await act(async()=>root.render(h(SessionNotificationControl,{owner:'owner',request})));
  assert.equal(host.querySelector('[aria-label="包含决定验证到期通知"]').checked,false);
  await act(async()=>button('读取通知状态').click());
  await act(async()=>{host.querySelector('[aria-label="包含决定验证到期通知"]').click();host.querySelector('[aria-label="包含会议到期待办通知"]').click();host.querySelector('[aria-label="授权本次会话Windows通知"]').click()});
  await act(async()=>button('启用本次会话Windows通知').click());
  assert.deepEqual(calls.at(-1),{action:'watch_notification_control',enabled:true,confirmed:true,meeting_due:true,decision_due:true});
  assert.match(host.querySelector(".session-enabled-topics").textContent,/决定验证到期/);assert.match(host.textContent,/决定版本/);assert.match(host.textContent,/会议期间/);assert.doesNotMatch(host.textContent,/字段无法核实/);
  ambiguous=true;await act(async()=>button('读取通知状态').click());assert.match(host.textContent,/身份或字段无法核实/);
 }finally{await act(async()=>root.unmount())}
});
test('decision notification navigation rechecks current root version, due time and handling cycle',async()=>{
 const cue={decision_id:'4'.repeat(32),cycle_id:'4'.repeat(32),due_ms:500};
 const d={id:cue.decision_id,root:'root',version:1,draft:{body:{stage:'plan',validation_ms:500}}};
 let decisions=[d],handling=[];const calls=[];
 const request=async o=>{calls.push(o.action);return o.action==='typed_decision_view'?{typed_decision_view:{decisions}}:{decision_alert_handling:handling}};
 assert.equal(await resolveDecisionNotification(cue,request,()=>600),d.id);
 assert.deepEqual(calls,['typed_decision_view','decision_alert_view']);
 decisions=[d,{...d,id:'6'.repeat(32),version:2}];assert.equal(await resolveDecisionNotification(cue,request,()=>600),null);decisions=[d];
 assert.equal(await resolveDecisionNotification(cue,request,()=>499),null);
 handling=[{id:'5'.repeat(32),decision_id:d.id,choice:'snooze',snoozed_until_ms:700}];
 assert.equal(await resolveDecisionNotification(cue,request,()=>701),null);
 const wake={...cue,cycle_id:handling[0].id};assert.equal(await resolveDecisionNotification(wake,request,()=>699),null);assert.equal(await resolveDecisionNotification(wake,request,()=>700),d.id);
 for(const choice of ['acknowledge','close']){handling[0].choice=choice;assert.equal(await resolveDecisionNotification(wake,request,()=>701),null)}
 handling[0].choice='reopen';assert.equal(await resolveDecisionNotification(wake,request,()=>701),d.id);
 handling=undefined;assert.equal(await resolveDecisionNotification(cue,request,()=>701),null);
});
test('meeting due scope defaults off, requires explicit opt-in and accepts canonical 32-character calendar identities',async()=>{
 const meeting={plan_id:'1'.repeat(32),candidate_id:'2'.repeat(32),cycle_id:'3'.repeat(32),index:0,due_ms:1706745600000};
 assert.equal(validMeetingCue(meeting),true);assert.equal(validMeetingCue({...meeting,candidate_id:'2'.repeat(64)}),false);
 assert.equal(validMeetingCue({...meeting,cycle_id:''}),false);assert.equal(validMeetingCue({...meeting,index:-1}),false);
 const host=document.createElement('div'),root=createRoot(host),calls=[];let enabled=false;
 const request=async o=>{calls.push(o);enabled=o.enabled??enabled;return {watch_scheduler:{owner:'owner',notifications:{...receipt(enabled),meeting_due:enabled,deliveries:enabled?[{notification_id:`meeting:${meeting.plan_id}:${meeting.candidate_id}:${meeting.cycle_id}`,job_id:'',run_id:'',completion_id:'',meeting,status:'submitted',failed:null,activated:false,history:'present'}]:[]}}}};
 const button=text=>[...host.querySelectorAll('button')].find(b=>b.textContent===text);
 try{
  await act(async()=>root.render(h(SessionNotificationControl,{owner:'owner',request})));
  assert.equal(host.querySelector('[aria-label="包含会议到期待办通知"]').checked,false);
  await act(async()=>button('读取通知状态').click());
  await act(async()=>host.querySelector('[aria-label="包含会议到期待办通知"]').click());
  assert.equal(button('启用本次会话Windows通知').disabled,true);
  await act(async()=>host.querySelector('[aria-label="授权本次会话Windows通知"]').click());
  await act(async()=>button('启用本次会话Windows通知').click());
  assert.deepEqual(calls.at(-1),{action:'watch_notification_control',enabled:true,confirmed:true,meeting_due:true});
  assert.match(host.querySelector(".session-enabled-topics").textContent,/会议到期待办/);assert.match(host.textContent,/会议期间/);assert.match(host.textContent,/当前系统历史存在/);
  assert.doesNotMatch(host.textContent,/字段无法核实/);
 }finally{await act(async()=>root.unmount())}
});
test('Windows notifications require owner receipt and explicit opt-in; a lost stop is reread without automatic resubmission',async()=>{
 const host=document.createElement('div'),root=createRoot(host);let enabled=false,lost=false;const calls=[];
 const request=async o=>{calls.push(o);if(o.action==='watch_notification_control'){enabled=o.enabled;if(lost)throw Error('lost stop receipt')}return {watch_scheduler:{owner:'owner',notifications:receipt(enabled)}}};
 const button=text=>[...host.querySelectorAll('button')].find(b=>b.textContent===text);
 try{
  await act(async()=>root.render(h(SessionNotificationControl,{owner:'owner',request})));
  assert.equal(button('启用本次会话Windows通知').disabled,true);
  await act(async()=>button('读取通知状态').click());assert.equal(button('启用本次会话Windows通知').disabled,true);
  await act(async()=>host.querySelector('input').click());
  await act(async()=>{button('启用本次会话Windows通知').click();button('启用本次会话Windows通知').click()});
  assert.deepEqual(calls.filter(o=>o.action==='watch_notification_control'),[{action:'watch_notification_control',enabled:true,confirmed:true}]);
  assert.equal(host.querySelector(".notification-session-row dd")?.textContent,"已开启");lost=true;
  await act(async()=>button('停止本次会话Windows通知').click());assert.match(host.textContent,/lost stop receipt/);assert.equal(button('启用本次会话Windows通知').disabled,true);
  await act(async()=>button('读取通知状态').click());assert.equal(host.querySelector(".notification-session-row dd")?.textContent,"未开启");assert.equal(calls.filter(o=>o.enabled===true).length,1);
 }finally{await act(async()=>root.unmount())}
});
test('foreign ownership, malformed deliveries and failed OS receipt never become success or user-seen claims',async()=>{
 const host=document.createElement('div'),root=createRoot(host);let response={watch_scheduler:{owner:'foreign',notifications:receipt(true)}};
 try{
  await act(async()=>root.render(h(SessionNotificationControl,{owner:'owner',request:async()=>response})));
  const read=()=>host.querySelector('button');await act(async()=>read().click());assert.match(host.textContent,/身份或字段无法核实/);assert.notEqual(host.querySelector(".notification-session-row dd")?.textContent,"已开启");
  response={watch_scheduler:{owner:'owner',notifications:{...receipt(),deliveries:[{notification_id:'n'}]}}};await act(async()=>read().click());assert.match(host.textContent,/身份或字段无法核实/);
  response={watch_scheduler:{owner:'owner',notifications:{...receipt(),error:'Windows disabled',deliveries:[{notification_id:'notice',job_id:'job',run_id:'run',completion_id:'completion',status:'failed',failed:'failure code',activated:false,history:'absent'}]}}};
  await act(async()=>read().click());assert.match(host.textContent,/Windows disabled/);assert.match(host.textContent,/不会自动重发/);assert.doesNotMatch(host.textContent,/已看见|已送达/);
  response={watch_scheduler:{owner:'owner',notifications:{...receipt(),permission:'unknown',registration_probe:{status:'removed',failed:'registration permission unknown'}}}};
  await act(async()=>read().click());assert.match(host.textContent,/通知身份注册探针：已提交并撤回/);assert.match(host.textContent,/registration permission unknown/);assert.equal(host.querySelector(".notification-permission-row dd").textContent,"未核实");assert.notEqual(host.querySelector(".notification-session-row dd")?.textContent,"已开启");
 }finally{await act(async()=>root.unmount())}
});

test('permission projection ignores a late response after the settings control unmounts',async()=>{
 const {SettingsSourceHostContext}=await server.ssrLoadModule('/src/SettingsSourcePortal.tsx');
 const host=document.createElement('div'),root=createRoot(host),projected=[];document.body.append(host);let release;
 try{
  await act(async()=>root.render(h(SettingsSourceHostContext.Provider,{value:{target:null,onNotificationPermission:value=>projected.push(value)}},h(SessionNotificationControl,{owner:'owner',request:()=>new Promise(resolve=>release=resolve)}))));
  await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent==='读取通知状态').click());
  await act(async()=>root.unmount());
  await act(async()=>{release({watch_scheduler:{owner:'owner',notifications:receipt()}});await Promise.resolve();});
  assert.equal(projected.includes('allowed'),false,'unmounted settings must not revive a permission snapshot');
 }finally{host.remove()}
});
