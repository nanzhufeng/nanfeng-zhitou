import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {sourceFundView,orderCandidate,terminationPreview,localOrdersView,localCancellation} from './testFixtures/fund-order-local.mjs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundOrderPanel}=await loader.ssrLoadModule('/src/FundOrderPanel.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>e.click())}
async function mount(extra){const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];let attempted=false;const request=async o=>{calls.push(o);if(o.action==='fund_view')return {fund_view:sourceFundView};if(o.action==='fund_orders_view')return attempted?extra(o):{fund_orders_view:localOrdersView()};if(o.action==='fund_termination_prepare')return {fund_order_preview:terminationPreview};attempted=true;return extra(o)};await act(async()=>root.render(h(FundOrderPanel,{readonly:false,request})));await click(c,'读取基金候选与投影');return {c,calls,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
async function prepare(c){await change(c,'终止订单ID',orderCandidate.id);await change(c,'本地撤回理由',terminationPreview.value.termination.reason);await change(c,'终止生效时间','2026-01-06T00:00:00.000');await click(c,'预览本地撤回')}
function terminationForm(c){return [...c.querySelectorAll('details')].find(e=>e.querySelector(':scope > summary')?.textContent==='终止已保存的待确认订单')}
test('order preview freezes every competing termination field until exact cancellation returns',async()=>{
 const {c,close}=await mount(async()=>({fund_orders_view:localOrdersView([localCancellation()])}));try{await prepare(c);const fields=[...terminationForm(c).querySelectorAll('input,select')];assert.ok(fields.length>=5);assert.ok(fields.every(e=>e.disabled),'termination fields and permissions must share the preview lock');await click(c,'取消基金订单预览');assert.ok(!c.querySelector('[aria-label="基金订单发布预览"]'));assert.ok(fields.every(e=>!e.disabled));assert.equal(c.querySelector('[aria-label="本地撤回理由"]').value,terminationPreview.value.termination.reason)}finally{await close()}
});
for(const fault of ['foreign-target','missing-time','duplicate'])test(`order cancellation ${fault} cannot discard the exact preview or enable competing writes`,async()=>{
 let valid=false;const {c,calls,close}=await mount(async()=>{
  const fact=localCancellation();if(!valid){if(fault==='foreign-target')fact.target_id='other-order';if(fault==='missing-time')delete fact.recorded_ms}
  return {fund_orders_view:localOrdersView(!valid&&fault==='duplicate'?[fact,structuredClone(fact)]:[fact])};
 });try{await prepare(c);await click(c,'取消基金订单预览');assert.ok(c.querySelector('[aria-label="基金订单发布预览"]'),'bad cancellation cannot clear the pending preview');assert.ok([...terminationForm(c).querySelectorAll('input,select')].every(e=>e.disabled));if(fault==='duplicate')assert.equal([...c.querySelectorAll('p')].filter(e=>e.textContent.startsWith('取消审阅')).length,0,'duplicate cancellation must not replace the valid visible history');valid=true;await click(c,'核对基金本地记录');assert.ok(!c.querySelector('[aria-label="基金订单发布预览"]'));assert.equal(calls.filter(o=>o.action==='fund_order_finish').length,1);assert.equal(c.querySelector('[aria-label="本地撤回理由"]').value,terminationPreview.value.termination.reason)}finally{await close()}
});
