import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const fixture=JSON.parse(readFileSync(process.env.NANFENG_FINANCIAL_RETURN_RECEIPT,'utf8'));
const browser=new Window({url:'http://financial-return.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.requestAnimationFrame=fn=>setTimeout(()=>fn(0),0);globalThis.cancelAnimationFrame=clearTimeout;
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
globalThis.fetch=async()=>{throw Error('External network disabled for original receipt replay')};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {SecurityOverview}=await server.ssrLoadModule('/src/SecurityOverview.tsx');
const calls=[],raw=fixture.response;
window.__TAURI_INTERNALS__={invoke:async(command,{request}={})=>{
 calls.push({command,request});
 if(command==='public_market_request')throw Error('No new public data in this replay');
 assert.equal(command,'ordinary_security_overview','No writes are authorized by this fixture');
 if(request.financial_query){
  const result=request.financial_query.kind==='annual'?raw.annual_reported_financials:raw.reported_financials;
  assert.deepEqual(request.financial_query,result.query,'Only exact archived query receipts may be replayed');
  return {...raw,reported_financials:result};
 }
 if(request.cash_query)throw Error('Cash ratio queries are outside this reading-state proof');
 return raw;
}};
after(async()=>{await server.close();await browser.happyDOM.close()});
test('actual security financial tabs retain the selected quarter and report category on return',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const click=(label,within=node)=>act(async()=>{const b=[...within.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(b,label);b.click();await new Promise(r=>setTimeout(r,15))});
 try{
  await act(async()=>{root.render(h(SecurityOverview,{namespace:fixture.namespace,entry:fixture.security,active:true,initialPage:'财务指标',onBack(){},onResearch(){}}));await new Promise(r=>setTimeout(r,20))});
  let metrics=node.querySelector('[aria-label="已披露财报指标"]');assert.ok(metrics);
  await click('独立季度',metrics);await act(async()=>{const select=metrics.querySelector('select[aria-label="披露财报口径"]');assert.ok(select);select.value=[...select.options].find(o=>o.textContent.includes('SEC EDGAR')).value;select.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,15))});assert.match(metrics.querySelector('.reported-financial-selection').textContent,/独立季度/);
  assert.ok(metrics.querySelector('.reported-financial-result'),JSON.stringify({text:metrics.textContent,calls:calls.map(c=>({command:c.command,query:c.request?.financial_query}))}));assert.match(metrics.querySelector('.reported-financial-result').textContent,/4\.92/);
  await click('财务报表');const reports=node.querySelector('[aria-label="公司财务报表"]');await click('独立季度',reports);
  await click('财务指标');metrics=node.querySelector('[aria-label="已披露财报指标"]');
  assert.match(metrics.querySelector('.reported-financial-selection').textContent,/独立季度/);
  assert.match(metrics.querySelector('.reported-financial-result').textContent,/4\.92/);
  await click('财务报表');
  assert.equal([...node.querySelector('[aria-label="公司财务报表"]').querySelectorAll('button')].find(b=>b.textContent==='独立季度').getAttribute('aria-pressed'),'true');
  assert.ok(calls.some(c=>c.request?.financial_query?.kind==='independent_quarter'));
  const reads=calls.filter(c=>c.request?.financial_query).length;await act(async()=>{await new Promise(r=>setTimeout(r,25))});assert.equal(calls.filter(c=>c.request?.financial_query).length,reads,'hidden metric page must not read');
  await act(async()=>root.render(h(SecurityOverview,{namespace:fixture.namespace+'-other',entry:fixture.security,active:true,initialPage:'财务指标',onBack(){},onResearch(){}})));
  assert.equal([...node.querySelector('[aria-label="公司财务报表"]').querySelectorAll('button')].find(b=>b.textContent==='全部').getAttribute('aria-pressed'),'true');
 }finally{await act(async()=>root.unmount());node.remove()}
});
