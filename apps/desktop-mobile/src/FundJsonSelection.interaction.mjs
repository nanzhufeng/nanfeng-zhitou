import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','navigator','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node','File'])Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
Object.defineProperty(navigator,'userAgent',{configurable:true,value:'Android'});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundOrderPanel}=await server.ssrLoadModule('/src/FundOrderPanel.tsx');
const {FundSettlementPanel}=await server.ssrLoadModule('/src/FundSettlementPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const row={candidate:{id:'order-one',draft:{kind:'subscribe',currency:'CNY',amount:'20',shares:null},order:{source_fingerprint:'order-fp'}},confirmation:null,lifecycle:{state:'pending'},projection:{state:'unknown',reason:'no_confirmed_order'},reconciliation:{result:{unknown:{reason:'projection_not_ready'}}}};
for(const [Component,kind,readLabel,fileLabel,selectLabel,permission,archiveLabel,action] of [
 [FundOrderPanel,'fund_confirmation','读取基金候选与投影','基金独立确认文件','确认资料候选ID','确认具有该文件的本地存储和展示权限','归档独立基金确认文件','fund_confirmation_archive'],
 [FundSettlementPanel,'fund_settlement','读取基金结算与现金','独立结算文件','结算订单','确认具有结算原文的本地存储和展示权限','归档基金结算文件','fund_settlement_archive']
])test(kind+' uses a reauthenticated native candidate and only explicit exact-order archive',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[],native=[];let files=[];
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{native.push({command,...args.request});return args.request.action==='choose'?{status:'staged'}:{status:'ready',candidateId:'source',name:'source.json',raw:[123,125]}}};
 const view=()=>({rows:[row],facts:files.map(file=>({kind:'file',file}))});
 const request=async op=>{calls.push(op);if(op.action===action){files=[{id:'file-one',order_id:op.order_id,name:op.name,raw:op.raw,raw_sha256:'fp',issues:[],wire:null}];return {}};
  if(op.action==='fund_view')return {fund_view:{files:[]}};if(op.action==='fund_orders_view')return {fund_orders_view:view()};if(op.action==='fund_settlement_view')return {fund_settlement_view:{files,receipts:[]}};throw Error('unexpected action '+op.action)};
 const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(button,label);assert.equal(button.disabled,false,label);button.click();await new Promise(r=>setTimeout(r,0))});
 const change=async(e,value)=>act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('change',{bubbles:true}))});
 try{
  await act(async()=>root.render(h(Component,{readonly:false,request})));await click(readLabel);
  assert.equal(host.querySelector('[aria-label="'+fileLabel+'"][type="file"]'),null,'Android avoids HTML picker');
  await click('选择'+fileLabel);assert.equal(calls.filter(o=>o.action===action).length,0);
  await act(async()=>{root.unmount()});const remount=createRoot(host);
  await act(async()=>remount.render(h(Component,{readonly:false,request})));await click(readLabel);
  await click('读取已选'+fileLabel);assert.equal(calls.filter(o=>o.action===action).length,0);
  await change(host.querySelector('[aria-label="'+selectLabel+'"]'),'order-one');
  const checkbox=[...host.querySelectorAll('label')].find(e=>e.textContent.includes(permission)).querySelector('input');await act(async()=>checkbox.click());
  await click(archiveLabel);assert.deepEqual(calls.find(o=>o.action===action),{action,order_id:'order-one',name:'source.json',raw:[123,125],authorized:true});
  assert.deepEqual(native,[{command:'financial_file_action',action:'choose',kind},{command:'financial_file_action',action:'read',kind}]);
  assert.equal(calls.some(o=>o.action.includes('finish')),false,'source archive creates no financial confirmation or cash');
  await act(async()=>remount.unmount());
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__}
});
