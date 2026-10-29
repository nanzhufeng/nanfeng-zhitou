import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-general-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual general Native USD/EUR factors retain disjoint subtotals, gross/tax and frozen sources',async()=>{
 const original=JSON.stringify(dto);
 for(const c of dto.cases){
  const result=await readFrozenContribution(c.frozen,async()=>({portfolio_return_contribution:c.contribution}));
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
   await act(async()=>root.render(h(ContributionResult,{report:result})));
   const text=host.querySelector('[aria-label="冻结一般混合因素"]').textContent,g=result.general_mixed_factors;
   for(const word of [`价格 ${g.price}`,`基金净值 ${g.nav}`,`毛利息 ${g.interest}`,`税款 ${g.tax}`,`汇率 ${g.fx}`,`合计 ${g.total} ${c.currency}`,`账户小计 ${g.accounts.total}`,`基金小计 ${g.funds.total}`])assert.ok(text.includes(word),word);
   assert.match(text,/本金回收不是收益/);assert.match(text,/实际到账净息已包含其中/);
   for(const raw of g.term_sources){const t=JSON.parse(raw);for(const d of t.deposits)assert.ok(text.includes(d.terms.id));}
   for(const mutation of ['old','unknown','missing','id','fingerprint','opening_prefix','closing_prefix','account_total','fund_total','account_fx','fund_fx','fund_source','term_source','offsetting_price_dividend','cash_kind','trade_source']){
    const f=structuredClone(c.frozen),r=structuredClone(c.contribution),v=r.general_mixed_factors;
    if(mutation==='old')delete f.general_factor_version;
    else if(mutation==='unknown')f.general_factor_version='unknown';
    else if(mutation==='missing')delete r.general_mixed_factors;
    else if(mutation==='id')v.frozen_id='foreign';
    else if(mutation==='fingerprint')v.source_fingerprint='foreign';
    else if(mutation.endsWith('prefix'))v[mutation]='{}';
    else if(mutation==='account_total')v.accounts.total=v.total;
    else if(mutation==='fund_total')v.funds.total=v.total;
    else if(mutation==='account_fx')v.accounts.fx='999';
    else if(mutation==='fund_fx')v.funds.fx_change='999';
    else if(mutation==='fund_source')v.funds.items[0].closing.source_refs=['foreign'];
    else if(mutation==='offsetting_price_dividend'){v.accounts.price=String(Number(v.accounts.price)+1);v.price=v.accounts.price;v.accounts.dividend='-1';v.dividend='-1';}
    else if(mutation==='cash_kind')v.accounts.cash[0].kind='Dividend';
    else if(mutation==='trade_source')v.accounts.trades[0].source='foreign';
    else v.term_sources[0]='{}';
    await assert.rejects(()=>readFrozenContribution(f,async()=>({portfolio_return_contribution:r})));
   }
  }finally{await act(async()=>root.unmount());host.remove();}
 }
 assert.equal(JSON.stringify(dto),original);
});
