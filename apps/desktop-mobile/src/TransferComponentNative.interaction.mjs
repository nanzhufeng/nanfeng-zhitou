import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-transfer-component-native-actual-final-02.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {readFrozenTransferCost}=await server.ssrLoadModule('/src/transferCostRead.ts');
const {ContributionResult,TransferCostResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native paired principal stays a component flow, costs remain actual, report FX and frozen versions bind',async()=>{
 const original=JSON.stringify(dto);
 for(const c of dto.cases){
  const result=await readFrozenContribution(c.frozen,async()=>({portfolio_return_contribution:c.contribution}));
  const cost=await readFrozenTransferCost(c.frozen,async()=>({portfolio_return_transfer_fee_tax_cost:c.cost}));
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
   await act(async()=>root.render(h('div',null,h(ContributionResult,{report:result}),h(TransferCostResult,{report:cost}))));
   assert.match(host.textContent,/已核配对转账的本金在账户间作为分项资金流扣除/);
   const eur=c.currency==='EUR',source=eur?'90.5':c.costs?'-5':'0',destination=eur?'73':'20';
   assert.ok(host.textContent.includes(`账本账户 ${c.accounts[0]}：${source} ${c.currency}`));
   assert.ok(host.textContent.includes(`账本账户 ${c.accounts[1]}：${destination} ${c.currency}`));
   const flowText=host.querySelector('[aria-label="冻结分项资金流"]').textContent;
   assert.ok(flowText.includes(`· ${eur?'-85':'-100'} ${c.currency} · 来源`));
   assert.ok(flowText.includes(`· ${eur?'85':'100'} ${c.currency} · 来源`));
   if(c.costs){assert.match(host.textContent,/原币费用 -2、税费 -3 USD/);assert.ok(host.textContent.includes(`报告币成本 ${eur?'-4.25':'-5'} ${c.currency}`));}
   if(eur){assert.match(host.textContent,/原币变化（按期末汇率）：13.5 EUR；汇率变化：150 EUR/);for(const id of cost.items[0].fx_observation_ids)assert.ok(host.textContent.includes(id));}
   for(const mutation of ['old_source','unknown_source','old_response','unknown_response']){
    const s=structuredClone(c.frozen),report=structuredClone(c.contribution);
    if(mutation==='old_source')delete s.contribution_version;
    if(mutation==='unknown_source')s.contribution_version='unapproved';
    if(mutation==='old_response')report.version='frozen-money-contribution-v2';
    if(mutation==='unknown_response')report.version='unapproved';
    await assert.rejects(()=>readFrozenContribution(s,async()=>({portfolio_return_contribution:report})),/版本|算法/);
   }
   const wrong=structuredClone(cost);wrong.frozen_id='other';
   await assert.rejects(()=>readFrozenTransferCost(c.frozen,async()=>({portfolio_return_transfer_fee_tax_cost:wrong})),/不一致/);
  }finally{await act(async()=>root.unmount());host.remove();}
 }
 assert.equal(JSON.stringify(dto),original);
});
