import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const {stages:actual,inputs}=JSON.parse(readFileSync(new URL('../../../.runtime/g08-holding-actual-02.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node','File'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {HoldingsFlow}=await server.ssrLoadModule('/src/HoldingsFlow.tsx');
const {FileFlow}=await server.ssrLoadModule('/src/FileFlow.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const account=actual.seeded.snapshot.account,securities=actual.seeded.securities;
const date=ms=>new Date(ms).toISOString().slice(0,19);
const utc=ms=>new Date(ms).toISOString().replace(/\.000Z$/,' UTC').replace(/Z$/,' UTC');
function button(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);return b}
async function click(c,text){const b=button(c,text);assert.equal(b.disabled,false,text);await act(async()=>{b.click();await new Promise(resolve=>setTimeout(resolve,0))})}
async function set(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`)??[...c.querySelectorAll('label')].find(e=>e.textContent.startsWith(label))?.querySelector('input,select');assert.ok(el,label);await act(async()=>{Object.getOwnPropertyDescriptor(el.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(el,value);el.dispatchEvent(new Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function check(c,label){const el=[...c.querySelectorAll('label')].find(e=>e.textContent.includes(label))?.querySelector('input[type=checkbox]');assert.ok(el,label);assert.equal(el.checked,false);assert.equal(el.disabled,false);await act(async()=>el.click())}
function reportVisible(c,report){
 const result=[...c.querySelectorAll('[aria-label="持仓核对结果"]')].find(el=>el.textContent.includes(report.file.name));
 assert.ok(result,'the actual report source must be readable');
 for(const row of report.rows){
  for(const [name,comparison] of [['数量',row.quantity],['成本',row.cost]]){
   assert.ok(result.textContent.includes(`${name}差额（本地−来源）：${comparison.difference??'未知'}`));
  }
  for(const v of [row.source_account,row.account,row.listing,row.symbol,row.currency])if(v)assert.ok(result.textContent.includes(v),v);
 }
 for(const v of [report.id,report.file.raw_sha256,report.request.evidence,utc(report.file.cutoff_ms),utc(report.known_ms)])assert.ok(result.textContent.includes(v),v);
 assert.ok(result.textContent.includes(report.request.basis==='trade_date'?'成交口径（含未交收）':'仅已交收持仓'));
 assert.ok(result.textContent.includes(report.request.cost_compatible?'本人声明成本口径可比':'未声明成本口径可比'));
 for(const scope of report.request.scopes){assert.ok(result.textContent.includes(scope.source_account));assert.ok(result.textContent.includes(scope.account));assert.ok(result.textContent.includes(scope.complete?'本人确认完整范围':'未确认完整范围'))}
 for(const mapping of report.request.mappings){assert.ok(result.textContent.includes(`第${mapping.line}行`));if(mapping.listing)assert.ok(result.textContent.includes(mapping.listing))}
 for(const row of report.file.document.rows){for(const v of [row.account,row.symbol,row.currency,row.asset_class,row.conid,row.report_date,...row.issues])if(v)assert.ok(result.textContent.includes(v),v)}
 for(const issue of report.file.document.issues)assert.ok(result.textContent.includes(issue),issue);
}

test('actual normal holding forms bind complete original inputs and expose differences and saved provenance',async()=>{
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);const calls=[],errors=[];
 const request=async op=>{calls.push(op);try{
 if(op.action==='activity_cash_mapping'){assert.deepEqual(op,inputs.mapping);return actual.mapping}
  if(op.action==='file_archive_activity'){assert.deepEqual(op,inputs.archived);return actual.archived}
  if(op.action==='holding_reports_page'){assert.deepEqual(op,inputs.reports);return actual.reports}
  if(op.action==='holding_sources'){assert.deepEqual(op,{action:'holding_sources',offset:0});return actual.sources}
  if(op.action==='holding_source'){assert.ok([actual.activity_source.holding_source.id,actual.flex_source.holding_source.id].includes(op.id));return op.id===actual.activity_source.holding_source.id?actual.activity_source:actual.flex_source}
  const stage=op.action==='holding_archive_from_file'?'activity_source':op.action==='holding_archive'?'flex_source':op.action==='holding_compare'?(op.request.file_id===actual.activity_source.holding_source.id?'activity_compared':'flex_compared'):null;
  assert.ok(stage,op.action);assert.deepEqual(op,inputs[stage]);return actual[stage];
 }catch(e){errors.push(e);throw e}};
 const props={accounts:[account],securities,readonly:false,request};
 try{
  let file;
  await act(async()=>root.render(h(FileFlow,{accounts:[account],securities,files:[],request,onOpenHoldingSource:source=>{file=source}})));
  const input=host.querySelector('[aria-label="选择 IBKR 中文活动报表只读归档"]');assert.ok(input);
  Object.defineProperty(input,'files',{configurable:true,value:[new window.File([Uint8Array.from(inputs.archived.raw)],inputs.archived.name,{type:'text/csv'})]});
  await act(async()=>{input.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(resolve=>setTimeout(resolve,0))});
  assert.ok(host.textContent.includes('Order 聚合 1'));
  await click(host,'使用此归档核对持仓');assert.deepEqual(file,actual.archived.file);
  await act(async()=>root.unmount());root=createRoot(host);
  await act(async()=>root.render(h(HoldingsFlow,{...props,requestedActivitySource:{fileId:file.id,rawSha256:file.raw_sha256,name:file.name,revision:1}})));
  await set(host,'持仓来源当地截止时点',date(inputs.activity_source.cutoff_ms));await set(host,'持仓来源 UTC 偏移（分钟）','0');
  await click(host,'使用已归档活动报表');
  assert.ok(host.textContent.includes('已确认券商来源归属'));
  assert.equal(host.querySelector('[aria-label="持仓账户 USD"]').value,account.id);
  await check(host,'已核对该来源账户原币的完整持仓范围');
  await set(host,'持仓证券 10',inputs.activity_compared.request.mappings[0].listing);
  await set(host,'来源数量口径','trade_date');
  const cost=[...host.querySelectorAll('label')].find(e=>e.textContent.includes('已核对来源成本'))?.querySelector('input');assert.equal(cost.checked,false);assert.equal(cost.disabled,true);
  await set(host,'持仓映射与口径依据',inputs.activity_compared.request.evidence);await click(host,'只读核对持仓');
  const activityResult=host.querySelector('[aria-label="持仓核对结果"]');assert.ok(activityResult.textContent.includes('unknown'));
  assert.equal(button(host,'只读核对持仓').disabled,true);
  await act(async()=>root.unmount());root=createRoot(host);
  await act(async()=>root.render(h(HoldingsFlow,props)));
  await set(host,'持仓来源当地截止时点',date(inputs.flex_source.cutoff_ms));await set(host,'持仓来源 UTC 偏移（分钟）','0');
  const upload=host.querySelector('[aria-label="选择持仓 CSV"]');const uploaded=new window.File([Uint8Array.from(inputs.flex_source.raw)],inputs.flex_source.name,{type:'text/csv'});
  Object.defineProperty(upload,'files',{configurable:true,value:[uploaded]});await act(async()=>upload.dispatchEvent(new Event('change',{bubbles:true})));
  // Wait for the real asynchronous file digest and archive receipt before mapping.
  for(let attempt=0;attempt<100&&!host.querySelector('[aria-label="持仓账户 USD"]');attempt++)await act(async()=>new Promise(resolve=>setTimeout(resolve,5)));
  assert.deepEqual(errors,[]);assert.ok(host.querySelector('[aria-label="持仓账户 USD"]'),'archive receipt must open the actual source');
  await set(host,'持仓账户 USD',account.id);await check(host,'已核对该来源账户原币的完整持仓范围');
  await set(host,'持仓证券 2',inputs.flex_compared.request.mappings[0].listing);await set(host,'来源数量口径','trade_date');await check(host,'已核对来源成本与本地移动平均及费税口径一致');
  await set(host,'持仓映射与口径依据',inputs.flex_compared.request.evidence);await click(host,'只读核对持仓');
  assert.equal(button(host,'只读核对持仓').disabled,true);
  await click(host,'读取已保存持仓对账');
  assert.equal([...host.querySelectorAll('summary')].filter(s=>actual.reports.holding_reports.some(r=>s.textContent===`${r.file.name} · ${r.status}`)).length,2);
  assert.deepEqual(errors,[]);
  assert.equal(calls.filter(op=>op.action==='holding_compare').length,2);
  for(const report of actual.reports.holding_reports)reportVisible(host,report);
 }finally{await act(async()=>root.unmount());host.remove()}
});

test('complete actual holding reports survive offline and read-only recovery in normal history with no form controls',async()=>{
 for(const stage of ['reopened','readonly','readonly_reopened']){
  const response=actual[`${stage}_reports`];assert.deepEqual(response.holding_reports,actual.reports.holding_reports);
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];
  try{
   await act(async()=>root.render(h(HoldingsFlow,{accounts:response.accounts,securities:response.securities,readonly:true,request:async op=>{calls.push(op);assert.deepEqual(op,inputs.reports);return response}})));
   await click(host,'读取已保存持仓对账');assert.equal(host.querySelectorAll('input,select').length,0);assert.equal(host.querySelectorAll('[aria-label="持仓核对结果"]').length,2);
   for(const report of response.holding_reports)reportVisible(host,report);
   assert.deepEqual(calls,[inputs.reports]);
  }finally{await act(async()=>root.unmount());host.remove()}
 }
});
