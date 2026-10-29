import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(readFileSync(process.env.NF_ETF_NATIVE_DTO,'utf8'));
const legacy=JSON.parse(readFileSync(process.env.NF_ETF_LEGACY_DTO,'utf8'));
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {BrokerMonthPositionSource}=await server.ssrLoadModule('/src/BrokerMonthPositionSource.tsx');
const {BrokerMonthParsedSource}=await server.ssrLoadModule('/src/BrokerMonthParsedSource.tsx');
const {BrokerPositionCoverage}=await server.ssrLoadModule('/src/BrokerPositionCoverage.tsx');
const {RecoveredPositionReceipts}=await server.ssrLoadModule('/src/RecoveredPositionReceipts.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const channel=request=>({owner:dto.owner,accounts:[dto.account],securities:dto.securities,request});
async function change(c,label,value){
 const e=c.querySelector('[aria-label="'+label+'"]');assert.ok(e,label);
 await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))});
}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(x=>x.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))})}
async function singleConfig(c,m,r){
 for(const [label,value] of [['月档持仓记录',r.stable_id],['持仓对账账户',m.account],['持仓对账证券',m.security.listing],['持仓报告时刻',m.report_clock],['持仓报告UTC偏移',String(m.offset_minutes)],['持仓数量口径',m.quantity_basis],['持仓对账依据',m.evidence],['持仓成本口径',m.cost_policy],['成本原券商账户',m.account_relation.broker_account]])await change(c,label,value);
 await act(async()=>c.querySelector('[aria-label="确认持仓对账范围"]').click());
}
async function coverageConfig(c){
 for(const [label,value] of [['覆盖账户',dto.scope.account],['覆盖报告时刻',dto.scope.report_clock],['覆盖UTC偏移',String(dto.scope.offset_minutes)],['覆盖数量口径',dto.scope.quantity_basis]])await change(c,label,value);
 for(const m of dto.scope.mappings)await change(c,'覆盖映射 '+m.conid,m.security.listing);
}
for(const entry of dto.cases)test('actual ETF Native quantity '+entry.view.receipt.cost_proof.quantity_status+' / cost '+entry.view.receipt.cost_proof.cost_status,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),descriptor=Object.getOwnPropertyDescriptor(globalThis,'crypto');
 Object.defineProperty(globalThis,'crypto',{configurable:true,value:{randomUUID:()=>entry.view.receipt.id}});
 try{
  await act(async()=>root.render(h(BrokerMonthPositionSource,{parsed:dto.parsed,source:'current-owned-source',channel:channel(async op=>{assert.deepEqual(op.mapping,entry.mapping);assert.equal(op.command_id,entry.view.receipt.id);return structuredClone(entry.response)})})));
  await singleConfig(c,entry.mapping,entry.view.receipt.record);await click(c,'比较原持仓投影');
  const result=c.querySelector('[aria-label="持仓对账回执"]');assert.ok(result);
  const labels={matched:'已一致',difference:'有差异',unknown:'待补'};assert.ok(result.textContent.includes('数量状态 '+labels[entry.view.receipt.cost_proof.quantity_status]));assert.ok(result.textContent.includes('成本状态 '+labels[entry.view.receipt.cost_proof.cost_status]));
 }finally{await act(async()=>root.unmount());c.remove();if(descriptor)Object.defineProperty(globalThis,'crypto',descriptor)}
});
test('single ETF consumer rejects unknown policy and changed-owner late reply',async()=>{
 const entry=dto.cases[0];
 for(const mode of ['policy','owner']){
  const c=document.createElement('div');document.body.append(c);const root=createRoot(c),descriptor=Object.getOwnPropertyDescriptor(globalThis,'crypto');let resolve;
  Object.defineProperty(globalThis,'crypto',{configurable:true,value:{randomUUID:()=>entry.view.receipt.id}});
  const ch=channel(()=>new Promise(r=>{resolve=r}));
  try{
   await act(async()=>root.render(h(BrokerMonthPositionSource,{parsed:dto.parsed,source:'owned',channel:ch})));await singleConfig(c,entry.mapping,entry.view.receipt.record);await click(c,'比较原持仓投影');
   if(mode==='owner')await act(async()=>root.render(h(BrokerMonthPositionSource,{parsed:dto.parsed,source:'owned',channel:{...ch,owner:'f'.repeat(32)}})));
   const response=structuredClone(entry.response);if(mode==='policy')response.broker_position_comparison.receipt.cost_proof.version=99;
   await act(async()=>{resolve(response);await new Promise(r=>setTimeout(r,0))});assert.equal(c.querySelector('[aria-label="持仓对账回执"]'),null);
  }finally{await act(async()=>root.unmount());c.remove();if(descriptor)Object.defineProperty(globalThis,'crypto',descriptor)}
 }
});
test('normal monthly entry shows actual ETF six coverage states and keeps technical details folded',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:{id:dto.parsed.raw_id,sha256:dto.parsed.raw_sha256,account:dto.parsed.source.account,period:dto.parsed.source.period,version:2},source:'current-owned-source',read:async()=>dto.parsed,rebuild:async()=>dto.parsed,economic:channel(async op=>{assert.deepEqual(op.scope,dto.scope);return structuredClone(dto.coverage_response)})})));
  await click(c,'读取已保存解析');await coverageConfig(c);await click(c,'审阅全部已解析持仓覆盖');
  const result=c.querySelector('[aria-label="持仓覆盖结果"]');assert.ok(result);
  for(const label of ['已匹配','差异','缺本地','缺来源覆盖','未映射','暂不支持'])assert.ok(result.textContent.includes(label),label);
  assert.ok(result.textContent.includes('部分核对／账户范围待认证'));assert.equal(result.querySelector('details').open,false);
  assert.deepEqual(JSON.parse(result.querySelector('pre').textContent),dto.coverage_response.broker_position_coverage);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('coverage rejects unknown policy and drops locked / changed-owner late reply',async()=>{
 for(const mode of ['policy','lock','owner']){
  const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let resolve;
  const ch=channel(()=>new Promise(r=>{resolve=r}));
  try{
   await act(async()=>root.render(h(BrokerPositionCoverage,{parsed:dto.parsed,source:'owned',channel:ch})));await coverageConfig(c);await click(c,'审阅全部已解析持仓覆盖');
   if(mode!=='policy')await act(async()=>root.render(h(BrokerPositionCoverage,{parsed:dto.parsed,source:'owned',channel:mode==='owner'?{...ch,owner:'f'.repeat(32)}:ch,blocked:mode==='lock'})));
   const response=structuredClone(dto.coverage_response);if(mode==='policy')response.broker_position_coverage.comparison_policy_version=99;
   await act(async()=>{resolve(response);await new Promise(r=>setTimeout(r,0))});assert.equal(c.querySelector('[aria-label="持仓覆盖结果"]'),null);
   if(mode==='policy')assert.ok(c.textContent.includes('覆盖结果未核实'));
  }finally{await act(async()=>root.unmount());c.remove()}
 }
});
test('actual authenticated v2 recovered ETF remains historical; unknown policy and lock are rejected',async()=>{
 const original=legacy.list_response;const candidate=original.location.split(/[\\/]/).pop();
 for(const mode of ['old','policy','lock','owner']){
  const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let resolve;
  try{
   const response=structuredClone(original);if(mode==='policy')response.broker_position_recovered.rows[0].receipt.cost_proof.version=99;
   const props={owner:dto.owner,candidate,blocked:false,request:async()=>mode==='lock'||mode==='owner'?new Promise(r=>{resolve=r}):response};
   await act(async()=>root.render(h(RecoveredPositionReceipts,props)));await click(c,'列出恢复库持仓回执');
   if(mode==='lock'||mode==='owner'){await act(async()=>root.render(h(RecoveredPositionReceipts,{...props,blocked:mode==='lock',owner:mode==='owner'?'f'.repeat(32):dto.owner})));await act(async()=>{resolve(response);await new Promise(r=>setTimeout(r,0))});assert.equal(c.querySelector('[aria-label^="恢复持仓回执 "]'),null);}
   else if(mode==='policy'){assert.ok(c.textContent.includes('未核实'));assert.equal(c.querySelector('[aria-label^="恢复持仓回执 "]'),null);}
   else {assert.ok(c.textContent.includes('历史 v2 ETF 回执保留原不支持语义'));const details=c.querySelector('[aria-label="持仓回执原件与来源明细"]');assert.equal(details.open,false);assert.deepEqual(JSON.parse(details.querySelector('pre').textContent),original.broker_position_recovered.rows[0].receipt);}
  }finally{await act(async()=>root.unmount());c.remove()}
 }
});
