import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-capital-fee-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
const {validateMixedFactors,exact,mul,neg,exactText}=await server.ssrLoadModule('/src/mixedFactorsRead.ts');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native nonzero settlement fees preserve principal, net cash and actual-day FX in original UI',async()=>{
 const original=JSON.stringify(dto);
 for(const c of dto.cases){
  const result=await readFrozenContribution(c.frozen,async()=>({portfolio_return_contribution:c.contribution}));
  const g=result.general_mixed_factors;
  assert.equal(g.total,c.currency==='USD'?'127':'236.2');
  assert.equal(g.accounts.total,c.currency==='USD'?'22':'119.91');
  assert.equal(g.funds.total,c.currency==='USD'?'105':'116.29');
  assert.equal(g.fee,c.currency==='USD'?'-3':'-2.57');
  await assert.rejects(()=>validateMixedFactors(g.funds,c.frozen,g.total));
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
   await act(async()=>root.render(h(ContributionResult,{report:result})));
   const text=host.querySelector('[aria-label="冻结一般混合因素"]').textContent;
   for(const word of [`账户小计 ${g.accounts.total}`,`基金小计 ${g.funds.total}`,`费用 ${g.fee}`])assert.ok(text.includes(word),word);
   for(const i of g.funds.items.filter(i=>i.fund))for(const l of i.capital_legs){
    const principal=exactText(mul(exact(l.share_delta),exact(l.confirmation_nav)));
    const convertedFee=exactText(neg(mul(exact(l.settlement_fee),exact(i.native_currency===c.currency?'1':l.conversion.rate))));
    for(const word of [l.receipt_id,`确认本金 ${principal}`,`实际净现金边界 ${l.native}`,`申赎费用 ${l.settlement_fee}`,`费用换算 ${convertedFee}`,new Date(l.at_ms).toISOString(),l.cash_flow_id,...l.conversion.observation_ids])assert.ok(text.includes(word),word);
   }
   const mutations=['old_general','old_fund','unknown','missing_fee','pair_fee','zero_fee','negative_fee','unknown_fee','net_as_principal','nav','fee_fx_date','fee_fx_amount','fee_fx_owner','wire','receipt_actual','receipt_fee','receipt_difference','receipt_unexplained','raw_flow','external_amount','external_missing','cash_total','fee_nav_offset','fee_fx_offset','subtotal'];
   for(const mutation of mutations){
    const f=structuredClone(c.frozen),r=structuredClone(c.contribution),v=r.general_mixed_factors;
    const cash=v.funds.items.find(i=>!i.fund),fund=v.funds.items.find(i=>i.fund),leg=fund.capital_legs[0];
    if(mutation==='old_general')f.general_factor_version=v.version='frozen-general-mixed-factors-v2-capital-boundaries';
    else if(mutation==='old_fund')v.funds.version='frozen-general-fund-component-factors-v2';
    else if(mutation==='unknown')f.general_factor_version=v.version='future';
    else if(mutation==='missing_fee')delete leg.settlement_fee;
    else if(mutation==='pair_fee')cash.capital_legs[0].settlement_fee='3';
    else if(mutation==='zero_fee')leg.settlement_fee='0';
    else if(mutation==='negative_fee')leg.settlement_fee='-2';
    else if(mutation==='unknown_fee')leg.settlement_fee='unknown';
    else if(mutation==='net_as_principal')leg.share_delta='20.8';
    else if(mutation==='nav')leg.confirmation_nav='2.6';
    else if(mutation==='fee_fx_date')leg.conversion.request.at_ms++;
    else if(mutation==='fee_fx_amount')leg.conversion.amount='999';
    else if(mutation==='fee_fx_owner')leg.conversion.request.owner='foreign';
    else if(mutation.startsWith('receipt_')||mutation==='wire'){
     const p=JSON.parse(leg.receipt_source);
     if(mutation==='wire')p.preview.file.raw[0]=0;
     else p.preview.amounts[{receipt_actual:'actual_amount',receipt_fee:'fee_amount',receipt_difference:'difference_from_confirmation',receipt_unexplained:'unexplained_difference'}[mutation]]='999';
     leg.receipt_source=JSON.stringify(p);
    }
    else if(mutation==='raw_flow')f.report.sources.flows.find(i=>i.id===leg.cash_flow_id).amount='-50';
    else if(mutation==='external_amount')r.request.components.find(i=>i.component_id===fund.id).external_flows[0].amount='999';
    else if(mutation==='external_missing')r.request.components.find(i=>i.component_id===cash.id).external_flows.pop();
    else if(mutation==='cash_total')cash.total='0';
    else if(mutation==='subtotal')v.funds.total=v.total;
    else {fund.fee=exactText(neg(exact('1')));if(mutation==='fee_nav_offset')fund.nav_change='999';else fund.fx_change='999';}
    await assert.rejects(()=>readFrozenContribution(f,async()=>({portfolio_return_contribution:r})),mutation);
   }
  }finally{await act(async()=>root.unmount());host.remove();}
 }
 assert.equal(JSON.stringify(dto),original);
});
