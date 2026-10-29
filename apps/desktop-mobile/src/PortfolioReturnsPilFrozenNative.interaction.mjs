import assert from 'node:assert/strict';
import fs from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {PortfolioReturnsPanel}=await server.ssrLoadModule('/src/PortfolioReturnsPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const dto=JSON.parse(fs.readFileSync(process.env.NF_PIL_NATIVE_DTO,'utf8'));
assert.equal(dto.frozen_producer,'actual mobile Runtime public prepare/finish; original Ledger owner; explicit confirmation');
assert.deepEqual(dto.readonly_income_sources,dto.income_sources);assert.deepEqual(dto.readonly_frozen,[dto.frozen]);
async function history(record,verify){
 const serialized=JSON.stringify(record),host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];
 try{
  await act(async()=>root.render(h(PortfolioReturnsPanel,{query:record.report.sources.closing.query,readonly:true,revision:0,request:async op=>{calls.push(op);assert.deepEqual(op,{action:'portfolio_return_history_page',offset:0});return {portfolio_return_history:[record]};}})));
  await act(async()=>{const button=[...host.querySelectorAll('button')].find(b=>b.textContent==='读取收益冻结历史');assert.ok(button);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  const report=host.querySelector('[aria-label="冻结范围收益"]');assert.ok(report);await verify(report,host);
  assert.equal(calls.length,1,'frozen history never rereads current sources or rebuilds classifications');assert.equal(JSON.stringify(record),serialized,'consumer keeps frozen money, fingerprints and full schema unchanged');
 }finally{await act(async()=>root.unmount());host.remove();}
}
test('actual Native frozen signed PIL remains classified on the readonly history consumer',async()=>{
 await history(dto.frozen,report=>{assert.match(report.textContent,/历史冻结/);assert.match(report.textContent,/10\.25 USD/);const classification=report.querySelector('[aria-label="券商收入分类边界"]');assert.ok(classification,'frozen report must display its own validated PIL classification');assert.match(classification.textContent,/12\.5 USD/);assert.match(classification.textContent,/-2\.25 USD/);assert.match(classification.textContent,/非发行人普通分红/);assert.match(classification.textContent,/不认定税务或公司权益/);});
});
test('missing-classification legacy frozen schema is unknown without rewriting money or fingerprints',async()=>{
 assert.equal(dto.legacy_fixture_is_old_producer,false,'this fixture proves the old schema consumer, not a historical producer');
 const record=dto.legacy_frozen_schema_fixture;assert.equal(record.report.fingerprint,dto.frozen.report.fingerprint);assert.deepEqual(record.report.result,dto.frozen.report.result);
 await history(record,report=>{const classification=report.querySelector('[aria-label="券商收入分类边界"]');assert.ok(classification);assert.match(classification.textContent,/未提供可信收入分类/);assert.doesNotMatch(classification.textContent,/非发行人普通分红/);assert.match(report.textContent,/10\.25 USD/);});
});
