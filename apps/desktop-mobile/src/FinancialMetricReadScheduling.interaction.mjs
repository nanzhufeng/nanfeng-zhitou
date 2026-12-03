import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://financial-return.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.requestAnimationFrame=fn=>setTimeout(()=>fn(0),0);globalThis.cancelAnimationFrame=clearTimeout;
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
globalThis.fetch=async()=>{throw Error('External network disabled for original receipt replay')};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {SecurityOverview}=await server.ssrLoadModule('/src/SecurityOverview.tsx');
const raw=JSON.parse(readFileSync(process.env.NANFENG_NATIVE_FINANCIAL_RECEIPT,'utf8'));
const calls=[];window.__TAURI_INTERNALS__={invoke:async(command,{request}={})=>{
 if(command==='public_market_request')throw Error('No network in archived reading test');
 assert.equal(command,'ordinary_security_overview');calls.push(request);
 if(request.financial_query)return new Promise(()=>{});
 if(request.cash_query)throw Error('Cash result must wait for the selected disclosed period');
 return raw;
}};
after(async()=>{await server.close();await browser.happyDOM.close()});
test('financial metrics requests only its aligned cash query and leaves the cash page independent',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 try{
  await act(async()=>{root.render(h(SecurityOverview,{namespace:'guest',entry:{id:'US:MSFT:USD:stock',symbol:'MSFT',name:'微软',venue:'US',currency:'USD',kind:'stock'},active:true,initialPage:'财务指标',onBack(){},onResearch(){}}));await new Promise(r=>setTimeout(r,30))});
  assert.ok(calls.some(r=>r.financial_query),'selected financial read begins');
  assert.equal(calls.filter(r=>r.cash_query&&!r.financial_query).length,0,'an unrelated cash-page read must not block the selected metrics read');
  const selected=calls.find(r=>r.financial_query);assert.equal(selected.cash_query.period_end,selected.financial_query.period_end);assert.equal(selected.cash_query.as_of_ms,selected.financial_query.as_of_ms);assert.equal(selected.cash_query.known_ms,selected.financial_query.known_ms);
  assert.match(node.textContent,/正在核对所选期间与来源/);
  await act(async()=>{[...node.querySelectorAll('button')].find(b=>b.textContent==='每股现金质量').click();await new Promise(r=>setTimeout(r,20))});
  assert.equal(calls.filter(r=>r.cash_query&&!r.financial_query).length,1,'the cash page still reads its own selected period');
 }finally{await act(async()=>root.unmount());node.remove()}
});
