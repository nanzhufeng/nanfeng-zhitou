import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {MeetingWorkflow}=await server.ssrLoadModule('/src/MeetingWorkflow.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
for(const policy of ['fund_entitlements_v4','fund_session_instant_v5'])test(`human chooses precise meeting policy ${policy} and preserves calendar and scope`,async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const period={index:0,label:'2024-01',from_ms:1704067199999,to_ms:1706745599999};
 const plan={id:'plan',draft:{scope_id:'scope',currency:'EUR',calendar:{offset_minutes:0}},scope:{label:'四资产'}};
 const calls=[];const request=async op=>{calls.push(op);return {};};
 const click=async text=>act(async()=>{const b=[...host.querySelectorAll('button')].find(v=>v.textContent===text);assert.ok(b,text);b.click();});
 try{
  await act(async()=>root.render(createElement(MeetingWorkflow,{plan,period,securities:[],request,onReview:()=>{},onExit:async()=>{}})));
  const choice=host.querySelector('select[aria-label="会议收益策略"]');assert.ok(choice,'new returns require explicit policy review');
  assert.equal(choice.value,'','no policy is silently approved');
  assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='按本期范围核对收益来源').disabled,true);
  await act(async()=>{choice.value=policy;choice.dispatchEvent(new Event('change',{bubbles:true}));});
  assert.match(host.textContent,/独立权益/);
  await click('按本期范围核对收益来源');await click('读取范围收益来源');
  assert.deepEqual(calls.find(v=>v.action==='portfolio_return_sources'),{action:'portfolio_return_sources',query:{from_ms:period.from_ms,summary:{currency:'EUR',at_ms:period.to_ms,known_ms:0,market_offset:0,market_max_age:300000,fx_max_age:300000,valuation_policy:policy,fund_scope:{id:'scope',nav_max_age_ms:604800000}}}});
 }finally{await act(async()=>root.unmount());host.remove();}
});
