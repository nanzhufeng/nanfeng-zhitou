import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {localOrdersView} from './testFixtures/fund-order-local.mjs';

// Explicit local DTOs. Delayed File I/O is real component behavior, not Native acceptance.
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundOrderPanel}=await loader.ssrLoadModule('/src/FundOrderPanel.tsx');
const {FundSettlementPanel}=await loader.ssrLoadModule('/src/FundSettlementPanel.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
const modes=[
 {name:'confirmation',Component:FundOrderPanel,load:'读取基金候选与投影',select:'确认资料候选ID',file:'基金独立确认文件',button:'归档独立基金确认文件',action:'fund_confirmation_archive'},
 {name:'termination',Component:FundOrderPanel,load:'读取基金候选与投影',select:'终止订单ID',file:'基金独立终止文件',button:'归档独立终止文件',action:'fund_termination_archive'},
 {name:'settlement',Component:FundSettlementPanel,load:'读取基金结算与现金',select:'结算订单',file:'独立结算文件',button:'归档基金结算文件',action:'fund_settlement_archive'},
];
const button=(c,text)=>{const b=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(b,text);return b};
// happy-dom does not include inherited fieldset state in :disabled.
const disabled=e=>e.disabled||Boolean(e.closest('fieldset[disabled]'));
async function choose(e,value){await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('change',{bubbles:true}))})}
async function fixture(mode,historyTransform=x=>x){
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 const history=localOrdersView(),order=history.rows[0].candidate.id;
 const request=async o=>{calls.push(o);if(o.action==='fund_orders_view')return {fund_orders_view:historyTransform(structuredClone(history))};if(o.action==='fund_view')return {fund_view:{accounts:[],platforms:[],files:[]}};if(o.action==='fund_settlement_view')return {fund_settlement_view:{files:[],receipts:[]}};if(o.action===mode.action)throw Error('local lost archive reply');throw Error('unexpected '+o.action)};
 const render=readonly=>act(async()=>root.render(h(mode.Component,{readonly,request})));
 await render(false);await act(async()=>button(c,mode.load).click());await choose(c.querySelector(`[aria-label="${mode.select}"]`),order);
 const input=c.querySelector(`[aria-label="${mode.file}"]`);assert.ok(input);
 let resolve,reject,reads=0;const pending=new Promise((a,b)=>{resolve=a;reject=b});
 await act(async()=>{Object.defineProperty(input,'files',{configurable:true,value:[{name:'local.json',size:2,arrayBuffer:()=>{reads++;return pending}}]});input.dispatchEvent(new window.Event('change',{bubbles:true}))});
 const section=button(c,mode.button).closest('details');await act(async()=>section.querySelector('input[type="checkbox"]').click());
 return {c,calls,order,render,get reads(){return reads},resolve:()=>resolve(Uint8Array.from([123,125]).buffer),reject:()=>reject(Error('file unavailable')),close:async()=>{await act(async()=>root.unmount());c.remove()}};
}
for(const mode of modes.filter(m=>m.name!=='settlement'))test(`${mode.name}: a different archive category cannot resolve a lost reply`,async()=>{
 let stored=false,exact=false;
 const f=await fixture(mode,history=>{
  if(stored)history.facts=[{kind:exact?(mode.name==='confirmation'?'file':'termination_file'):(mode.name==='confirmation'?'termination_file':'file'),file:{id:'local-archive',order_id:history.rows[0].candidate.id,name:'local.json',raw:[123,125],raw_sha256:'a'.repeat(64),wire:null,issues:[]}}];
  return history;
 });
 try{
  await act(async()=>button(f.c,mode.button).click());await act(async()=>{f.resolve();await Promise.resolve()});stored=true;
  await act(async()=>button(f.c,'核对基金原文归档').click());
  assert.equal(disabled(button(f.c,mode.button)),true,'same bytes in a different category do not confirm this archive');
  exact=true;await act(async()=>button(f.c,'核对基金原文归档').click());
  assert.equal(f.c.querySelector(`[aria-label="${mode.select}"]`).value,'');assert.equal(f.calls.filter(o=>o.action===mode.action).length,1);
 }finally{await f.close()}
});
for(const mode of modes){
 test(`${mode.name}: file read freezes competing inputs and duplicate clicks before any archive request`,async()=>{
  const f=await fixture(mode);try{
   const b=button(f.c,mode.button);
   await act(async()=>{b.click();b.click()});
   try{
    assert.equal(f.reads,1,'one read for a double click in the same event turn');
    assert.equal(disabled(f.c.querySelector(`[aria-label="${mode.select}"]`)),true,'order cannot change while bytes are in flight');
    assert.equal(disabled(b),true);
    assert.equal(f.calls.filter(o=>o.action===mode.action).length,0);
   }finally{await act(async()=>{f.resolve();await Promise.resolve()})}
   assert.equal(f.calls.filter(o=>o.action===mode.action).length,1);
   const sent=f.calls.find(o=>o.action===mode.action);assert.equal(sent.order_id,f.order);assert.deepEqual(sent.raw,[123,125]);
   assert.equal(disabled(button(f.c,mode.button)),true,'uncertain archive retains its independent recovery lock');
  }finally{await f.close()}
 });
 test(`${mode.name}: read failure preserves file, permission and order without an uncertain write`,async()=>{
  const f=await fixture(mode);try{
   await act(async()=>button(f.c,mode.button).click());await act(async()=>{f.reject();await Promise.resolve()});
   assert.match(f.c.textContent,/file unavailable/);assert.equal(f.calls.filter(o=>o.action===mode.action).length,0);
   assert.equal(f.c.querySelector(`[aria-label="${mode.select}"]`).value,f.order);assert.equal(disabled(button(f.c,mode.button)),false);
  }finally{await f.close()}
 });
 test(`${mode.name}: revocation or unmount before file completion cannot archive`,async()=>{
  for(const boundary of ['readonly','readonly-then-restored','unmount']){
   const f=await fixture(mode);let closed=false;try{
    await act(async()=>button(f.c,mode.button).click());
    if(boundary.startsWith('readonly')){await f.render(true);if(boundary==='readonly-then-restored')await f.render(false)}else{await f.close();closed=true}
    await act(async()=>{f.resolve();await Promise.resolve()});assert.equal(f.calls.filter(o=>o.action===mode.action).length,0,boundary);
   }finally{if(!closed)await f.close()}
  }
 });
}
