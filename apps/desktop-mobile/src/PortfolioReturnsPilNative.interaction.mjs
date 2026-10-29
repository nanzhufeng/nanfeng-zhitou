import assert from 'node:assert/strict';
import fs from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {PortfolioReturnsPanel}=await server.ssrLoadModule('/src/PortfolioReturnsPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const dto=JSON.parse(fs.readFileSync(process.env.NF_PIL_NATIVE_DTO,'utf8'));
const actual=dto.income_sources;
assert.equal(actual.flows.length,2);
assert.deepEqual(actual.flows.map(f=>f.amount),['12.5','-2.25']);
async function withSources(sources,verify){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const requests=[];
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{query:sources.closing.query,readonly:false,revision:0,context:{from_ms:sources.opening.query.at_ms,label:'Actual isolated Native PIL DTO'},request:async operation=>{requests.push(operation);assert.equal(operation.action,'portfolio_return_sources');return {portfolio_return_sources:sources};}})));
  await act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent==='读取范围收益来源');assert.ok(b);b.click();await new Promise(resolve=>setTimeout(resolve,0));});
  await verify(host);
  assert.equal(requests.length,1,'classification display only reads original sources');
 }finally{await act(async()=>root.unmount());host.remove();}
}
test('actual Native signed PIL sources expose classification and limits without issuer dividend inference',async()=>{
 await withSources(actual,host=>{
  const classification=host.querySelector('[aria-label="券商收入分类边界"]');assert.ok(classification,'verified PIL classification must be readable');
  assert.match(classification.textContent,/PIL/);assert.match(classification.textContent,/非发行人普通分红/);assert.match(classification.textContent,/不认定税务或公司权益/);
  assert.match(classification.textContent,/12\.5 USD/);assert.match(classification.textContent,/-2\.25 USD/);
  assert.match(host.textContent,/范围判断 内部流/);
 });
});
test('legacy sources without typed classification remain unknown despite identical amounts and broker proof',async()=>{
 const legacy=structuredClone(actual);delete legacy.income_classifications;
 await withSources(legacy,host=>{
  const classification=host.querySelector('[aria-label="券商收入分类边界"]');assert.ok(classification);
  assert.match(classification.textContent,/未提供可信收入分类/);assert.doesNotMatch(classification.textContent,/非发行人普通分红/);
 });
});
