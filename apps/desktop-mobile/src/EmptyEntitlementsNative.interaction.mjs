import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(await readFile(new URL('../../../.runtime/g10-empty-entitlements-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
const {ContributionResult}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
const {CurrencySummaryPanel}=await server.ssrLoadModule('/src/CurrencySummaryPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const click=async(host,label)=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false,label);await act(async()=>b.click());};
test('actual Native v4 empty entitlement input renders zero distribution with complete v6 factors',async()=>{
 const original=JSON.stringify(dto),result=await readFrozenContribution(dto.frozen,async()=>({portfolio_return_contribution:dto.contribution}));
 const m=result.mixed_fund_factors;assert.equal(m.version,'frozen-fund-cash-factors-v6');
 assert.deepEqual([m.nav_change,m.dividend,m.fee,m.tax,m.fx_change,m.total],['90','0','0','0','120','210']);
 const i=m.items.find(i=>i.fund);assert.deepEqual([i.distribution.originals,i.distribution.events,i.distribution.consumptions],[[],[],[]]);
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{await act(async()=>root.render(h(ContributionResult,{report:result})));assert.match(host.textContent,/210 EUR/);assert.match(host.textContent,/在途净额 0 USD/);assert.doesNotMatch(host.textContent,/Unknown/);}finally{await act(async()=>root.unmount());host.remove();}
 assert.equal(JSON.stringify(dto),original);
});
test('ordinary home, manual summary and return source queries use v4 for the selected scope and v2 without it',async()=>{
 // Only IPC transport is isolated. Frozen financial data above comes from the actual Native log.
 const closing=dto.sources.closing,scope=closing.fund_portfolio.scope;
 const accounts=closing.rows.map(r=>({id:r.account,currency:r.currency,label:r.label}));
 const inventory={cash:accounts,groups:closing.fund_portfolio.rows.map(r=>({group:r.group,sources:r.sources})),scopes:[scope]};
 const calls=[];
 const request=async op=>{calls.push(structuredClone(op));
  if(op.action==='summary_scope_view')return {summary_scope_inventory:inventory};
  if(op.action==='summary_read')return {summary:{...closing,query:op.query}};
  if(op.action==='portfolio_return_history'||op.action==='portfolio_return_history_page')return {portfolio_return_history:[],portfolio_return_history_page:{items:[],next_offset:null}};
  return {};
 };
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(CurrencySummaryPanel,{accounts,readonly:true,revision:0,autoRead:true,home:true,request})));
  const auto=calls.filter(c=>c.action==='summary_read');assert.ok(auto.length);assert.ok(auto.every(c=>c.query.valuation_policy==='fund_entitlements_v4'&&c.query.fund_scope.id===scope.id));
  await click(host,'读取跨币汇总');assert.equal(calls.filter(c=>c.action==='summary_read').at(-1).query.valuation_policy,'fund_entitlements_v4');
  await click(host,'读取范围收益来源');const query=calls.filter(c=>c.action==='portfolio_return_sources').at(-1).query.summary;assert.equal(query.valuation_policy,'fund_entitlements_v4');assert.equal(query.fund_scope.id,scope.id);
  const select=host.querySelector('[aria-label="已确认组合范围"]');assert.ok(select);
  await act(async()=>{select.value='';select.dispatchEvent(new Event('change',{bubbles:true}));});
  const plain=calls.filter(c=>c.action==='summary_read').at(-1).query;assert.equal(plain.valuation_policy,'trade_date_v2');assert.equal(plain.fund_scope,null);
  assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='读取范围收益来源').disabled,true);
  assert.equal(calls.filter(c=>c.action==='portfolio_return_sources').length,1,'no scope cannot query range returns');
 }finally{await act(async()=>root.unmount());host.remove();}
});
