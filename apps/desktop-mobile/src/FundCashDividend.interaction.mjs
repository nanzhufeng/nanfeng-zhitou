import assert from 'node:assert/strict';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const win=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?win:win[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundOrderPanel}=await server.ssrLoadModule('/src/FundOrderPanel.tsx');
const calls=[];const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
try{
 await act(async()=>root.render(h(FundOrderPanel,{readonly:false,request:async()=>({})})));
 const kind=host.querySelector('[aria-label="基金申请种类"]');
 // Supply an actual confirmed identity option through the existing read action.
 await act(async()=>root.render(h(FundOrderPanel,{readonly:false,request:async o=>{calls.push(o);return o.action==='fund_view'?{fund_view:{files:[{account_reference:'A',receipt:{},file:{id:'S',parsed:{status:'confirmed',fund_code:'SERIES001',currency:'CNY'}}}]}}:{fund_orders_view:{facts:[],rows:[],at_ms:0}}}})));
 await act(async()=>{[...host.querySelectorAll('button')].find(b=>b.textContent==='读取基金候选与投影').click();});
 const select=host.querySelector('[aria-label="基金申请种类"]');assert.ok(select);
 await act(async()=>{select.value='cash_dividend';select.dispatchEvent(new Event('change',{bubbles:true}));});
 assert.ok(host.querySelector('[aria-label="分红来源编号"]'),'cash dividend must expose the optional independent distribution reference');
 assert.match(host.textContent,/可选/);assert.match(host.textContent,/独立/);
 const edit=async(label,value)=>{const el=host.querySelector(`[aria-label="${label}"]`);assert.ok(el);await act(async()=>{if(el.tagName==='SELECT'){el.value=value;el.dispatchEvent(new Event('change',{bubbles:true}));}else{Object.getOwnPropertyDescriptor(win.HTMLInputElement.prototype,'value').set.call(el,value);el.dispatchEvent(new Event('input',{bubbles:true}));}});};
 await edit('基金订单身份来源','S');await edit('基金申请币种','CNY');await edit('基金申请数值','16');await edit('基金申请理由','independent original');await edit('分红来源编号','distribution-2026-01-05');
 const prepare=[...host.querySelectorAll('button')].find(b=>b.textContent==='预览本地基金候选');assert.ok(prepare&&!prepare.disabled);await act(async()=>prepare.click());
 const op=calls.find(o=>o.action==='fund_order_prepare');assert.equal(op.draft.kind,'cash_dividend');assert.equal(op.draft.distribution_ref,'distribution-2026-01-05');assert.equal(op.draft.amount,'16');assert.ok(!calls.some(o=>o.action==='fund_order_finish'),'preview must not publish automatically');

 await act(async()=>{select.value='subscribe';select.dispatchEvent(new Event('change',{bubbles:true}));});
 assert.equal(host.querySelector('[aria-label="分红来源编号"]'),null);
 console.log('cash dividend optional source reference interaction passed');
}finally{await act(async()=>root.unmount());host.remove();await server.close();await win.happyDOM.close();}
