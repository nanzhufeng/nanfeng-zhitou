import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ValuationVersionComparison}=await server.ssrLoadModule('/src/ValuationVersionComparison.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const publication=(id,version,thesis,evidence,fair,assumption)=>({id,version,frozen_candidate:{model:'price_earnings',as_of_ms:1700000000000,valid_until_ms:1800000000000,thesis:{id:thesis},financial_evidence:[{evidence_id:evidence}],assumptions:[assumption],risks:['利润率回落']},calculation:{status:{status:'computed',details:{currency:'USD',scenarios:[fair[0],fair[1],fair[2]],fair_range:[fair[0],fair[2]],ideal_range:['8','16'],attractive_price:'7'}}}});
const first=publication('a'.repeat(32),1,'1'.repeat(32),'2'.repeat(32),['10','15','20'],'原材料成本稳定');
const second=publication('b'.repeat(32),2,'3'.repeat(32),'4'.repeat(32),['12','17','22'],'产品毛利率改善');

test('two exact valuation publications reveal changed source anchors, assumptions and frozen values',async()=>{
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 try{
  await act(async()=>root.render(createElement(ValuationVersionComparison,{publications:[first,second]})));
  assert.equal(container.querySelector('[aria-label="估值版本差异表"]'),null);
  for(const [label,id] of [['比较估值左版',first.id],['比较估值右版',second.id]])await act(async()=>{const field=container.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(field,id);field.dispatchEvent(new window.Event('change',{bubbles:true}))});
  const table=container.querySelector('[aria-label="估值版本差异表"]');
  assert.ok(table);
  assert.match(table.textContent,new RegExp(first.id));
  assert.match(table.textContent,new RegExp(second.id));
  assert.match(table.textContent,new RegExp('2'.repeat(32)));
  assert.match(table.textContent,new RegExp('4'.repeat(32)));
  assert.match(table.textContent,/原材料成本稳定/);
  assert.match(table.textContent,/产品毛利率改善/);
  assert.match(table.textContent,/10 — 20 USD／股/);
  assert.match(table.textContent,/12 — 22 USD／股/);
  assert.ok(table.querySelectorAll('[aria-label$="发生变化"]').length>=4);
 }finally{await act(async()=>root.unmount());container.remove()}
});

const fullPublication=(model)=>({...structuredClone(first),frozen_candidate:{...structuredClone(first.frozen_candidate),model,currency:'USD',monetary_unit:'millions',share_unit:'thousands',forecast_start_ms:Date.parse('2026-01-01T00:00:00Z'),forecast_end_ms:Date.parse('2029-01-01T00:00:00Z'),applicability:'normalized_positive_non_financial',applicability_reason:'稳定盈利企业',per_share_scenarios:[{value:'1',multiple:'10'},{value:'2',multiple:'15'},{value:'3',multiple:'20'}],scenarios:[{fcff:'10',multiple:'10'},{fcff:'20',multiple:'15'},{fcff:'30',multiple:'20'}],dcf:{discount_rate:'0.10',scenarios:[{annual_fcff:['10','11','12'],terminal_growth:'0.01'},{annual_fcff:['20','22','24'],terminal_growth:'0.02'},{annual_fcff:['30','33','36'],terminal_growth:'0.03'}]},excess_cash:'20',interest_bearing_debt:'10',basic_shares:'10000',incremental_dilution:'0',ideal_margin:'0.2',attractive_margin:'0.4'}});
async function compare(a,b,check){
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container),before=JSON.stringify([a,b]);
 try{
  await act(async()=>root.render(createElement(ValuationVersionComparison,{publications:[a,b]})));
  for(const [label,id] of [['比较估值左版',a.id],['比较估值右版',b.id]])await act(async()=>{const field=container.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(field,id);field.dispatchEvent(new window.Event('change',{bubbles:true}))});
  const row=label=>{const found=[...container.querySelectorAll('tbody tr')].find(tr=>tr.querySelector('th')?.textContent===label);assert.ok(found,`missing comparison row: ${label}`);return found};
  await check(row,container);assert.equal(JSON.stringify([a,b]),before,'comparison must not mutate frozen inputs');
 }finally{await act(async()=>root.unmount());container.remove()}
}
for(const model of ['price_earnings','equity_free_cash_flow_multiple','fcff_forward_multiple','fcff_dcf'])test(`${model} comparison reveals changed frozen inputs even when price outputs match`,async()=>{
 const a=fullPublication(model),b=structuredClone(a);b.id='b'.repeat(32);b.version=2;
 Object.assign(b.frozen_candidate,{forecast_end_ms:Date.parse('2030-01-01T00:00:00Z'),applicability_reason:'周期调整后的盈利',ideal_margin:'0.25',attractive_margin:'0.45'});
 if(model==='price_earnings'||model==='equity_free_cash_flow_multiple')b.frozen_candidate.per_share_scenarios[1]={value:'2.500000001',multiple:'16'};
 else{Object.assign(b.frozen_candidate,{monetary_unit:'thousands',share_unit:'millions',excess_cash:'21',interest_bearing_debt:'11',basic_shares:'11',incremental_dilution:'0.5'});b.frozen_candidate.scenarios[1]={fcff:'21.000000001',multiple:'16'};b.frozen_candidate.dcf.discount_rate='0.11';b.frozen_candidate.dcf.scenarios[1]={annual_fcff:['20','22','25.000000001'],terminal_growth:'0.025'};}
 await compare(a,b,(row)=>{
  for(const label of ['预测期间（UTC）','适用性依据','理想安全边际','吸引力安全边际'])assert.ok(row(label).querySelector('[aria-label$="发生变化"]'),label);
  assert.match(row('预测期间（UTC）').textContent,/2029-01-01T00:00:00.000Z.*2030-01-01T00:00:00.000Z/);
  assert.equal(row('公允价值区间').querySelector('[aria-label$="发生变化"]'),null);
  if(model==='price_earnings'||model==='equity_free_cash_flow_multiple'){
   assert.match(row(model==='price_earnings'?'Base 每股盈利与倍数':'Base 每股自由现金流与倍数').textContent,/2.500000001.*16/);
   assert.match(row('净现金／股本桥').textContent,/不适用/);
  }else{
   for(const label of ['金额单位','股数单位','超额现金','有息债务','基础股数','增量稀释股数'])assert.ok(row(label).querySelector('[aria-label$="发生变化"]'),label);
   if(model==='fcff_dcf'){assert.match(row('Base 年度 FCFF 路径').textContent,/20 → 22 → 25.000000001/);assert.match(row('Base 永续增长率').textContent,/0.025/);assert.match(row('折现率（WACC）').textContent,/0.11/)}
   else assert.match(row('Base FCFF 与倍数').textContent,/21.000000001.*16/);
  }
 });
});

test('missing and invalid frozen periods remain missing and unknown calculations retain reasons',async()=>{
 const a=fullPublication('fcff_dcf'),b=structuredClone(a);b.id='b'.repeat(32);b.version=2;
 delete a.frozen_candidate.forecast_end_ms;b.frozen_candidate.forecast_end_ms=b.frozen_candidate.forecast_start_ms-1;
 a.calculation={formula_version:'dcf-v1',status:{status:'unknown',details:['缺少折现率']}};b.calculation=structuredClone(a.calculation);
 a.frozen_candidate.excess_cash=null;b.frozen_candidate.excess_cash='0';
 await compare(a,b,row=>{assert.match(row('预测期间（UTC）').textContent,/未提供完整有效的起止时间/);assert.doesNotMatch(row('预测期间（UTC）').textContent,/2026|2029/);assert.match(row('计算状态').textContent,/缺少折现率/);assert.equal(row('超额现金').querySelectorAll('td')[0].textContent,'未记录');assert.match(row('超额现金').querySelectorAll('td')[1].textContent,/^0 百万 USD/)});
});

test('same source ids with changed fingerprints and frozen sensitivity remain distinguishable',async()=>{
 const a=fullPublication('fcff_forward_multiple'),b=structuredClone(a);b.id='b'.repeat(32);b.version=2;
 a.frozen_candidate.thesis.fingerprint='a'.repeat(64);b.frozen_candidate.thesis.fingerprint='b'.repeat(64);
 a.frozen_candidate.financial_evidence[0].fingerprint='c'.repeat(64);b.frozen_candidate.financial_evidence[0].fingerprint='d'.repeat(64);
 a.calculation.status.details.sensitivity=[['1','2','3'],['4','5','6'],['7','8','9']];b.calculation.status.details.sensitivity=[['1','2','3'],['4','5.000000001','6'],['7','8','9']];
 await compare(a,b,row=>{for(const label of ['Thesis 指纹','财务证据指纹','Base 敏感性结果'])assert.ok(row(label).querySelector('[aria-label$="发生变化"]'));assert.match(row('Base 敏感性结果').textContent,/4 \/ 5.000000001 \/ 6 USD／股/)});
});

test('cross-model comparison retains each model inputs and marks the other side inapplicable',async()=>{
 const a=fullPublication('price_earnings'),b=fullPublication('fcff_dcf');b.id='b'.repeat(32);b.version=2;
 await compare(a,b,row=>{assert.equal(row('Base 每股盈利与倍数').querySelectorAll('td')[1].textContent,'不适用 · 已变化');assert.equal(row('Base 年度 FCFF 路径').querySelectorAll('td')[0].textContent,'不适用');assert.match(row('Base 年度 FCFF 路径').textContent,/20 → 22 → 24/)});
});
