import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-general-entitlement-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
const {validateMixedFactors}=await server.ssrLoadModule('/src/mixedFactorsRead.ts');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native general independent rights plus capital fees bind original reader and UI',async()=>{
 const original=JSON.stringify(dto);
 for(const c of dto.cases){
  const result=await readFrozenContribution(c.frozen,async()=>({portfolio_return_contribution:c.contribution}));
  const g=result.general_mixed_factors,usd=c.currency==='USD',fund=g.funds.items.find(i=>i.fund);
  assert.equal(g.total,usd?'157':'263.2');assert.equal(g.accounts.total,usd?'22':'119.91');assert.equal(g.funds.total,usd?'135':'143.29');
  for(const [key,a,b] of [['price','20','18'],['nav','113','101.7'],['dividend','28','24.64'],['interest','3','2.7'],['fee','-4','-3.46'],['tax','-3','-2.69'],['fx','0','122.31']])assert.equal(g[key],usd?a:b,key);
  assert.equal(g.accounts.fx,usd?'0':'100.11');assert.equal(g.funds.fx_change,usd?'0':'22.2');
  assert.equal(fund.distribution.consumptions[0].consumption.net,'25');assert.equal(fund.distribution.consumptions[0].shares,'10');
  await assert.rejects(()=>validateMixedFactors(g.funds,c.frozen,g.total));
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
   await act(async()=>root.render(h(ContributionResult,{report:result})));
   const text=host.querySelector('[aria-label="冻结一般混合因素"]').textContent;
   for(const word of [`账户小计 ${g.accounts.total}`,`基金小计 ${g.funds.total}`,`费用 ${g.fee}`,'本期毛权益 28','内部再投核销 25','实际扣费','实际扣税','申赎费用','确认本金','实际净现金边界'])assert.ok(text.includes(word),word);
   for(const p of fund.distribution.originals)for(const word of [p.publication.original_id,p.publication.original_sha256,p.publication.receipt_id])assert.ok(text.includes(word),word);
   for(const e of fund.distribution.events)for(const word of [new Date(e.at_ms).toISOString(),...e.conversion.observation_ids])assert.ok(text.includes(word),word);
   for(const mutation of ['old_general','old_component','unknown','missing_capital_fee','missing_pair','netcash','raw_receipt','capital_date','missing_original','sha','parent','coverage','pending','prefix','consumption','shares','event_date','event_fx','gross','fee','tax','cash_rights','cash_total','fund_subtotal','account_fx','external','offset']){
    const f=structuredClone(c.frozen),r=structuredClone(c.contribution),v=r.general_mixed_factors,i=v.funds.items.find(i=>i.fund),cash=v.funds.items.find(i=>!i.fund),d=i.distribution;
    if(mutation==='old_general')f.general_factor_version=v.version='frozen-general-mixed-factors-v3-settlement-fees';
    else if(mutation==='old_component')v.funds.version='frozen-general-fund-component-factors-v3-settlement-fees';
    else if(mutation==='unknown')f.general_factor_version=v.version='future';
    else if(mutation==='missing_capital_fee')delete i.capital_legs[0].settlement_fee;
    else if(mutation==='missing_pair')cash.capital_legs.pop();
    else if(mutation==='netcash')i.capital_legs[0].native='50';
    else if(mutation==='raw_receipt')i.capital_legs[0].receipt_source='{}';
    else if(mutation==='capital_date')i.capital_legs[0].conversion.request.at_ms++;
    else if(mutation==='missing_original')d.originals.shift();
    else if(mutation==='sha')d.originals[0].publication.original_sha256='0'.repeat(64);
    else if(mutation==='parent')d.originals[1].publication.supersedes_original_id='foreign';
    else if(mutation==='coverage'){f.period_coverage.source_refs.pop();v.funds.coverage.source_refs.pop();}
    else if(mutation==='pending')f.report.sources.closing.fund_portfolio.rows[0].pending_distribution.amount='1';
    else if(mutation==='prefix')d.closing_end++;
    else if(mutation==='consumption')d.consumptions[0].consumption.net='28';
    else if(mutation==='shares')d.consumptions[0].shares='11';
    else if(mutation==='event_date')d.events.find(e=>e.kind==='fee').at_ms++;
    else if(mutation==='event_fx')d.events.find(e=>e.kind==='fee').conversion.request.at_ms++;
    else if(mutation==='gross')i.dividend='29';
    else if(mutation==='fee')i.fee=usd?'-1':'-.89';
    else if(mutation==='tax')i.tax='0';
    else if(mutation==='cash_rights')cash.distribution=structuredClone(d);
    else if(mutation==='cash_total')cash.total='0';
    else if(mutation==='fund_subtotal')v.funds.total=v.total;
    else if(mutation==='account_fx')v.accounts.fx='0';
    else if(mutation==='external')r.request.components.find(p=>p.component_id===i.id).external_flows[0].amount='999';
    else {i.nav_change='114';i.dividend='27';}
    if(mutation==='account_fx'&&usd)continue;
    await assert.rejects(()=>readFrozenContribution(f,async()=>({portfolio_return_contribution:r})),mutation);
   }
  }finally{await act(async()=>root.unmount());host.remove();}
 }
 assert.equal(JSON.stringify(dto),original);
});
