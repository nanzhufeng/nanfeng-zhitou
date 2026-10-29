import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-period-file-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native original file executions, prefix and period costs reach the existing contribution UI',async()=>{
 const original=JSON.stringify(dto);
 for(const c of dto.cases){
  const report=await readFrozenContribution(c.frozen,async()=>({portfolio_return_contribution:c.contribution}));
  const g=report.general_mixed_factors;
  assert.equal(g.total,c.currency==='USD'?'128':'237.1');
  assert.equal(g.price,c.currency==='USD'?'23':'20.7');
  assert.equal(g.fee,c.currency==='USD'?'-3':'-2.7');
  assert.equal(g.tax,c.currency==='USD'?'-3':'-2.7');
  assert.equal(g.accounts.trades.length,3);assert.equal(g.accounts.costs.length,2);
  for(const o of dto.originals){
   const t=g.accounts.trades.find(t=>t.id===o.trade.id);
   assert.deepEqual(t,o.trade);assert.equal(o.location.file_id,o.file.id);
   assert.ok(o.receipt.commits.some(commit=>commit.imported.some(trade=>trade.id===t.id)));
  }
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
   await act(async()=>root.render(h(ContributionResult,{report})));
   const text=host.querySelector('[aria-label="冻结一般混合因素"]').textContent;
   for(const t of g.accounts.trades)for(const word of [t.id,t.source,t.execution_price])assert.ok(text.includes(word),word);
   for(const cost of g.accounts.costs)assert.ok(text.includes(`原币费用 ${cost.fee}、税款 ${cost.tax}`));
   for(const mutation of ['trade_source','trade_fee','trade_missing','cost_source','cost_fee','cost_tax','cost_missing','cost_duplicate','prefix','frozen','offsetting']){
    const f=structuredClone(c.frozen),r=structuredClone(c.contribution),v=r.general_mixed_factors;
    if(mutation==='trade_source')v.accounts.trades[1].source='foreign-original';
    else if(mutation==='trade_fee')v.accounts.trades[1].fee='999';
    else if(mutation==='trade_missing')v.accounts.trades.pop();
    else if(mutation==='cost_source')v.accounts.costs[0].source='foreign-original';
    else if(mutation==='cost_fee')v.accounts.costs[0].fee='999';
    else if(mutation==='cost_tax')v.accounts.costs[0].tax='999';
    else if(mutation==='cost_missing')v.accounts.costs.pop();
    else if(mutation==='cost_duplicate')v.accounts.costs.push(structuredClone(v.accounts.costs[0]));
    else if(mutation==='prefix')v.opening_prefix='{}';
    else if(mutation==='frozen')v.frozen_id='foreign';
    else {v.price=String(Number(v.price)+1);v.fee=String(Number(v.fee)-1);}
    await assert.rejects(()=>readFrozenContribution(f,async()=>({portfolio_return_contribution:r})),mutation);
   }
  }finally{await act(async()=>root.unmount());host.remove();}
 }
 assert.equal(JSON.stringify(dto),original);
});
