import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-calendar-actual-01.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
const {MeetingCalendarPanel}=await server.ssrLoadModule('/src/MeetingCalendarPanel.tsx');
const {SellFollowupPanel}=await server.ssrLoadModule('/src/SellFollowupPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
for(const row of actual)test(`normal ${row.kind} history and current draft survive exact native rejection`,async()=>{
 const normal=row.normal[row.kind],meeting=row.kind==='meeting',sell=row.kind==='sell';
 const operation=meeting?{action:'meeting_view',plan_id:null,start:null}:{action:sell?'sell_followup_view':'typed_decision_view'};
 const Component=meeting?MeetingCalendarPanel:sell?SellFollowupPanel:TypedDecisionPanel;
 const buttonText=meeting?'读取会议日历':sell?'读取卖后跟踪':'读取决定与执行关联';
 const label=meeting?'会议计划名称':sell?'卖后计划撤销理由':'决定标题';
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 const request=async o=>{assert.deepEqual(o,operation);calls.push(o);if(calls.length===1)return normal;throw row.error};
 const button=()=>[...c.querySelectorAll('button')].find(b=>b.textContent===buttonText);
 try{
  await act(async()=>root.render(createElement(Component,{readonly:false,securities:normal.securities,request,journal:true})));
  assert.equal(calls.length,0);
  await act(async()=>{button().click();await new Promise(r=>setTimeout(r,20))});
  assert.deepEqual(calls,[operation]);
  const input=c.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);
  await act(async()=>{const proto=input.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(input,'Retain current human draft');input.dispatchEvent(new window.Event('input',{bubbles:true}))});
  const normalText=c.textContent;
  for(let i=0;i<2;i++){
   assert.equal(button().disabled,false);
   await act(async()=>{button().click();await new Promise(r=>setTimeout(r,20))});
   assert.ok([...c.querySelectorAll('[role="status"]')].some(e=>e.textContent===row.error));
   assert.match(row.error,/第\d+行，第\d+列/);assert.doesNotMatch(row.error,/synthetic-private|C:\/private|token-account/);
   assert.equal(input.value,'Retain current human draft');
   assert.equal(c.textContent.includes('eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeef'),false);
   const id=meeting?normal.meeting_view.plans[0].id:sell?normal.sell_followup_view.plans[0].id:normal.typed_decision_view.decisions[0].id;
   assert.ok(normalText.includes(id));assert.ok(c.textContent.includes(id),'retain original normal history');
  }
  assert.deepEqual(calls,[operation,operation,operation]);
  assert.equal(row.allOriginalBytesPreserved,true);assert.equal(row.badHistoryBytesPreserved,true);
 }finally{await act(async()=>root.unmount());c.remove()}
});
