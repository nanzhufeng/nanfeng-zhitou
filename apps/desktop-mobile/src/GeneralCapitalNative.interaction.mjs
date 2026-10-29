import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-general-capital-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
const {validateMixedFactors}=await server.ssrLoadModule('/src/mixedFactorsRead.ts');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual capital Native USD/EUR source pairs and disjoint fund/account subtotals reach original UI',async()=>{
 const original=JSON.stringify(dto);
 for(const c of dto.cases){
  const result=await readFrozenContribution(c.frozen,async()=>({portfolio_return_contribution:c.contribution}));
  const g=result.general_mixed_factors;
  assert.equal(g.total,c.currency==='USD'?'130':'238.9');
  assert.equal(g.funds.total,c.currency==='USD'?'108':'118.86');
  assert.equal(g.accounts.fx,c.currency==='USD'?'0':'100.24');
  await assert.rejects(()=>validateMixedFactors(g.funds,c.frozen,g.total));
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
   await act(async()=>root.render(h(ContributionResult,{report:result})));
   const text=host.querySelector('[aria-label="冻结一般混合因素"]').textContent;
   assert.ok(text.includes(`基金小计 ${g.funds.total}`));
   for(const i of g.funds.items.filter(i=>i.fund))for(const l of i.capital_legs){
    for(const word of [l.receipt_id,`确认份额变化 ${l.share_delta}`,`确认 NAV ${l.confirmation_nav}`,`实际本金 ${l.native}`,l.cash_flow_id])assert.ok(text.includes(word),word);
   }
   for(const mutation of ['old','fund_version','subtotal','cash_total','pair_missing','receipt','wire','shares','nav','cash_amount','date','owner','fx','raw_flow','external_id','external_amount','external_date','external_missing','fund_external_amount','external_duplicate','offsetting']){
    const f=structuredClone(c.frozen),r=structuredClone(c.contribution),v=r.general_mixed_factors;
    const cash=v.funds.items.find(i=>!i.fund),fund=v.funds.items.find(i=>i.fund),leg=fund.capital_legs[0];
    if(mutation==='old')f.general_factor_version='frozen-general-mixed-factors-v1';
    else if(mutation==='fund_version')v.funds.version='frozen-fund-cash-factors-v2';
    else if(mutation==='subtotal')v.funds.total=v.total;
    else if(mutation==='cash_total')cash.total='0';
    else if(mutation==='pair_missing')cash.capital_legs.pop();
    else if(mutation==='receipt')leg.receipt_source='{}';
    else if(mutation==='wire'){const p=JSON.parse(leg.receipt_source);p.preview.file.raw[0]=0;leg.receipt_source=JSON.stringify(p);}
    else if(mutation==='shares')leg.share_delta='21';
    else if(mutation==='nav')leg.confirmation_nav='3';
    else if(mutation==='cash_amount')cash.capital_legs[0].native='-51';
    else if(mutation==='date')leg.at_ms++;
    else if(mutation==='owner')leg.conversion.request.owner='foreign';
    else if(mutation==='fx')leg.conversion.rate='0.99';
    else if(mutation==='raw_flow')f.report.sources.flows.find(i=>i.id===leg.cash_flow_id).source='{}';
    else if(mutation==='fund_external_amount')r.request.components.find(i=>i.component_id===fund.id).external_flows[0].amount='999';
    else if(mutation.startsWith('external_')){const flows=r.request.components.find(i=>i.component_id===cash.id).external_flows,flow=flows[0];if(mutation==='external_id')flow.flow_id='foreign';else if(mutation==='external_date')flow.at_ms++;else if(mutation==='external_missing')flows.pop();else if(mutation==='external_duplicate')flows.push(structuredClone(flow));else flow.amount='-999';}
    else {fund.nav_change=String(Number(fund.nav_change)+1);fund.fx_change=String(Number(fund.fx_change)-1);}
    await assert.rejects(()=>readFrozenContribution(f,async()=>({portfolio_return_contribution:r})),mutation);
   }
  }finally{await act(async()=>root.unmount());host.remove();}
 }
 assert.equal(JSON.stringify(dto),original);
});
