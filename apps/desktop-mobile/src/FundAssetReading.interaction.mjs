import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {createElement as h,act} from 'react';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[key]=key==='window'?browser:browser[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundAssetWorkspace}=await server.ssrLoadModule('/src/FundAssetWorkspace.tsx');
const {FundSummaryPanel}=await server.ssrLoadModule('/src/FundSummaryPanel.tsx');
const {FundHoldingsPanel}=await server.ssrLoadModule('/src/FundHoldingsPanel.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const group={id:'group',account:'account',catalog:'catalog',fund:'fund',label:'合成基金',fund_code:'SYN',anchor:'source',explicit_account:true};
const scope={id:'scope',owner:'owner',label:'合成基金范围',groups:[group],cash_accounts:[],reason:'本人选择',confirmed_ms:1};
const holding={owner:'owner',account:'account',account_label:'合成账户',platform:'southern',catalog:'catalog',fund:'fund',fund_name:'合成基金',fund_code:'SYN',currency:'CNY',orders:['order'],pending_orders:0,projection:{state:'ready',projection:{confirmed_shares:'9',book_cost:'18',realized_pnl:'0',cash_dividend_entitlement:'0',confirmed_nav:'2',nav_date_ms:1,version:'v2',input_fingerprint:'orders'}}};
function report(query){return {query:{...query,known_ms:query.known_ms||query.at_ms},fingerprint:'b'.repeat(64),status:'complete_estimate',total:'27',rows:[],fund_portfolio:{scope,excluded_cash:[],excluded_groups:[],nav_max_age_ms:604800000,rows:[{group,sources:['valuation-source'],currency:'CNY',confirmed_shares:'9',value:'27',nav:{state:'official',nav:'3',nav_date_ms:query.at_ms-1000},converted:{amount:'27',rate:'1',issue:null},issues:[]}]}};}
function profit(value){return {version:'fund-profit-components-v1',summary_fingerprint:value.fingerprint,currency:value.query.currency,at_ms:value.query.at_ms,known_ms:value.query.known_ms,held:'9',cumulative:'9',latest:null,latest_issue:'period_comparison_not_read',rows:[{group_id:group.id,currency:'CNY',projection_fingerprint:'a'.repeat(64),basis:{market_value:'27',book_cost:'18',realized:'0',cash_dividends:'0',pending_distribution:'0',reinvestment_income:'0'},nav_date_ms:1,held:'9',cumulative:'9',converted_held:{amount:'9',rate:'1',issue:null},converted_cumulative:{amount:'9',rate:'1',issue:null},issues:[]}]};}
function orderSources(op){return {fund_profit_order_sources:{summary_fingerprint:op.summary.fingerprint,group_id:op.group_id,at_ms:op.summary.query.at_ms,known_ms:op.summary.query.known_ms,offset:op.offset,total:1,next_offset:null,rows:[{order:{id:'c'.repeat(32),owner:'owner',account:group.account,catalog:group.catalog,fund:group.fund,currency:'CNY',kind:'opening_position',requested_amount:'18',requested_shares:'9',order_date_ms:1,source_fingerprint:'d'.repeat(64),reverses:null},confirmations:[{id:'e'.repeat(32),order_id:'c'.repeat(32),confirmed_shares:'9',confirmed_value:'18',confirmed_nav:'2',confirmation_date_ms:1,nav_date_ms:1,disclosure_date_ms:1,evidence_fingerprint:'f'.repeat(64),official:true}],lifecycle:'confirmed'}]}};}
async function fixture(extraRead,options={}){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];
 const request=async op=>{calls.push(op);if(extraRead){const result=extraRead(op);if(result)return result;}if(op.action==='summary_scope_view')return {summary_scope_inventory:{cash:[],groups:[{group,sources:['source']}],scopes:[scope]}};if(op.action==='summary_read'){const value=report(op.query);return {summary:value,summary_fund_performance:options.profit?profit(value):undefined};}if(op.action==='fund_profit_order_sources')return orderSources(op);if(op.action==='fund_orders_view')return {fund_orders_view:{at_ms:Date.now(),holdings:[holding]}};if(op.action==='summary_history')return {summary_history:[]};if(op.action==='portfolio_return_history_page')return {portfolio_return_history:[]};throw Error('Unexpected write '+op.action)};
 const render=(active=true)=>act(async()=>{root.render(h(FundAssetWorkspace,{active,holdings:h(FundHoldingsPanel,{embedded:true,active,revision:0,request}),summary:(showSources,onBack)=>h(FundSummaryPanel,{active,revision:0,owner:'owner',request,showSources,onBack,scopeRequest:options.writer?request:undefined,readonly:options.readonly??!options.writer}),confirmation:null,reconciliation:null,exposure:null}));await new Promise(r=>setTimeout(r,0))});
 await render();await act(async()=>{await new Promise(r=>setTimeout(r,0))});
 const click=async(label,root=host)=>{const buttons=[...root.querySelectorAll('button')].filter(b=>(b.getAttribute('aria-label')??b.textContent)===label);assert.equal(buttons.length,1,label);assert.equal(buttons[0].disabled,false);await act(async()=>buttons[0].click())};
 return {host,calls,render,click,close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
// Labels survive the accepted split of confirmed/estimated valuation columns.
function fundCell(f,label){const cell=f.host.querySelector(`.confirmed-fund-scroll tbody td[data-label="${label}"]`);assert.ok(cell,`missing fund field ${label}`);return cell;}
function assertSourceMetric(root,label,value,withDate=false){const fields=[...root.querySelectorAll('.fund-profit-summary > div')].filter(field=>field.querySelector('dt')?.textContent===label);assert.ok(fields.length,`missing source metric ${label}`);for(const field of fields){const dd=field.querySelector('dd');if(withDate){assert.equal(dd.querySelector('strong')?.textContent,value);const notes=dd.querySelectorAll('small');assert.equal(notes[0]?.textContent,'CNY');assert.ok(notes[1]?.textContent);}else assert.equal(dd.textContent,value);}}
test('fund holdings reuse the selected scoped valuation and preserve historical order detail',async()=>{
 const f=await fixture();try{
  const cells=f.host.querySelectorAll('.confirmed-fund-scroll tbody td');assert.equal(cells.length,6);assert.equal(fundCell(f,'确认市值').textContent,'27CNY');assert.equal(fundCell(f,'估算市值').textContent,'—');assert.equal(fundCell(f,'最新收益').textContent,'—日期待核验');assert.equal(fundCell(f,'持有收益').textContent,'—');assert.equal(fundCell(f,'累计收益').textContent,'—›');
  await act(async()=>f.host.querySelector('[aria-label="查看合成基金持仓"]').click());
  assert.match(f.host.querySelector('[aria-label="当前范围持仓估值"]').textContent,/27 CNY/);const navField=[...f.host.querySelectorAll('.fund-holding-position-fields > div')].find(field=>field.querySelector('dt')?.textContent==='订单确认净值');assert.ok(navField);assert.equal(navField.querySelector('dd').textContent,'2 CNY');
  await f.click('返回基金持仓');assert.equal(f.host.querySelectorAll('.confirmed-fund-scroll tbody tr').length,1);
  assert.ok(f.calls.every(op=>['summary_scope_view','summary_read','fund_orders_view'].includes(op.action)));
 }finally{await f.close()}
});
test('all three fund-more analysis entries read the same scope and return to the fund, without a portfolio redirect',async()=>{
 const f=await fixture();try{
  for(const label of ['收益分析','配置分析','风险分析']){
   await act(async()=>{f.host.querySelector('.asset-more-actions').open=true});await f.click(label,f.host.querySelector('[aria-label="基金更多"]'));
   const dialog=f.host.querySelector('[role="dialog"][aria-label="资产分析"]');assert.ok(dialog);assert.equal(dialog.querySelector('[aria-label="资产分析分类"] [aria-pressed=true]').textContent,label);
   if(label==='配置分析'){assert.match(dialog.textContent,/范围内基金/);assert.match(dialog.textContent,/合成基金/);assert.match(dialog.textContent,/27/);}
   await f.click('返回资产',dialog);assert.equal(Boolean(f.host.querySelector('[role="dialog"]')),false);assert.ok(f.host.querySelector('.confirmed-fund-scroll'));
  }
  assert.ok(f.calls.some(op=>op.action==='summary_history'));assert.ok(f.calls.some(op=>op.action==='portfolio_return_history_page'));assert.ok(f.calls.every(op=>['summary_scope_view','summary_read','fund_orders_view','summary_history','portfolio_return_history_page'].includes(op.action)));
 }finally{await f.close()}
});
test('a currency change immediately removes the old valuation and leaving rejects its late response',async()=>{
 let resolve;const f=await fixture(op=>op.action==='summary_read'&&op.query.currency==='USD'?new Promise(r=>{resolve=()=>r({summary:report(op.query),summary_fund_performance:profit(report(op.query))})}):undefined,{profit:true});
 try{
  await act(async()=>{f.host.querySelector('.asset-more-actions').open=true});await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));
  await act(async()=>{const input=f.host.querySelector('[aria-label="基金显示币种"]');input.value='USD';input.dispatchEvent(new Event('change',{bubbles:true}))});
  await f.click('返回基金汇总');assert.equal(f.host.querySelectorAll('.confirmed-fund-scroll tbody td')[1].querySelector('strong').textContent,'—');assert.deepEqual([...f.host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent),['—','—','—','—']);
  await f.render(false);await act(async()=>resolve());assert.equal(f.host.querySelectorAll('.confirmed-fund-scroll tbody tr').length,0);
 }finally{await f.close()}
});

async function editScope(f){
 await act(async()=>{f.host.querySelector('.asset-more-actions').open=true});await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));await f.click('管理已确认统计范围');
}
async function fillScope(f){
 for(const [label,value] of [['统计范围名称','新基金范围'],['统计范围核对理由','已核对本人精确基金账户']])await act(async()=>{const input=f.host.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new Event('input',{bubbles:true}));});
 await act(async()=>f.host.querySelector('[aria-label="范围基金 group"]').click());
}
function scopeWriter(lostReply=false){
 const scopes=[scope],writes=[];let preview;
 const read=op=>{
  if(op.action==='summary_scope_view')return Promise.resolve({summary_scope_inventory:{cash:[],groups:[{group,sources:['source']}],scopes:[...scopes]}});
  if(op.action==='summary_read'){const value=report(op.query);value.fund_portfolio.scope=scopes.find(s=>s.id===op.query.fund_scope.id);return Promise.resolve({summary:value});}
  if(op.action==='summary_scope_prepare'){writes.push(op);preview={id:'new-scope',draft:op.draft,groups:[group],input_fingerprint:'scope-fingerprint'};return Promise.resolve({summary_scope_preview:preview});}
  if(op.action==='summary_scope_finish'){writes.push(op);assert.equal(op.token,preview.id);if(op.publish){assert.equal(op.confirmed,true);scopes.push({...scope,id:preview.id,label:preview.draft.label,reason:preview.draft.reason,cash_accounts:preview.draft.cash_accounts});if(lostReply)return Promise.reject(Error('acknowledgement lost'));}return Promise.resolve({});}
 };
 return {read,writes};
}
test('fund source management keeps drafts mounted and confirms through the original scope protocol',async()=>{
 const store=scopeWriter(),f=await fixture(store.read,{writer:true});try{
  await editScope(f);await fillScope(f);await f.click('返回基金汇总');
  await act(async()=>{f.host.querySelector('.asset-more-actions').open=true});await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));
  assert.equal(f.host.querySelector('[aria-label="统计范围名称"]').value,'新基金范围');
  await f.click('预览所选统计范围');const preview=f.host.querySelector('[aria-label="统计范围确认预览"]');assert.ok(preview);await act(async()=>preview.querySelector('input[type=checkbox]').click());await f.click('确认保存统计范围');
  await act(async()=>{await new Promise(r=>setTimeout(r,0))});assert.equal(f.host.querySelector('[aria-label="基金统计范围"]').value,'new-scope');assert.ok(f.host.querySelector('[aria-label="基金估值来源"]').textContent.includes('新基金范围'));
  assert.equal(store.writes.filter(r=>r.action==='summary_scope_finish'&&r.publish).length,1);
  await f.click('返回基金汇总');assert.equal(fundCell(f,'确认市值').textContent,'27CNY');
 }finally{await f.close()}
});
test('a lost scope acknowledgement is resolved by rereading the same preview, with no repeated write',async()=>{
 const store=scopeWriter(true),f=await fixture(store.read,{writer:true});try{
  await editScope(f);await fillScope(f);await f.click('预览所选统计范围');await act(async()=>f.host.querySelector('[aria-label="统计范围确认预览"] input[type=checkbox]').click());await f.click('确认保存统计范围');
  assert.match(f.host.querySelector('.fund-scope-mapping [role=alert]').textContent,/写入结果未确定/);await f.click('核对原统计范围预览');await act(async()=>{await new Promise(r=>setTimeout(r,0))});
  assert.equal(f.host.querySelector('[aria-label="基金统计范围"]').value,'new-scope');assert.equal(store.writes.filter(r=>r.action==='summary_scope_finish'&&r.publish).length,1);
 }finally{await f.close()}
});
test('readonly fund scope management never exposes prepare or confirm actions',async()=>{
 const store=scopeWriter(),f=await fixture(store.read,{writer:true,readonly:true});try{await editScope(f);assert.equal(f.host.querySelector('[aria-label="统计范围名称"]'),null);assert.equal(store.writes.length,0);}finally{await f.close()}
});

test('fund summary displays source-bound profits and masks the same values in source details',async()=>{
 const f=await fixture(undefined,{profit:true});try{
  const values=()=>[...f.host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent);
  assert.deepEqual(values(),['27','—','9','9']);await f.click('隐藏金额');assert.deepEqual(values(),['••••','••••','••••','••••']);
  await act(async()=>f.host.querySelector('.asset-more-actions').open=true);await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));
  assertSourceMetric(f.host.querySelector('.fund-profit-sources'),'持有收益','••••CNY');assertSourceMetric(f.host.querySelector('.fund-profit-sources'),'累计收益','••••CNY');assert.equal([...f.host.querySelectorAll('.fund-profit-breakdown dd')].filter(e=>e.textContent.includes('••••')).length,6);
  assert.match(f.host.querySelector('.fund-profit-sources').textContent,/最新收益保持未知/);
  assert.ok(f.calls.every(op=>['summary_scope_view','summary_read','fund_orders_view'].includes(op.action)));
 }finally{await f.close()}
});
test('a mismatched profit fingerprint keeps valuation visible and profit unknown',async()=>{
 const f=await fixture(op=>{if(op.action==='summary_read'){const value=report(op.query);return {summary:value,summary_fund_performance:{...profit(value),summary_fingerprint:'different-source'}};}});
 try{assert.deepEqual([...f.host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent),['27','—','—','—']);}finally{await f.close()}
});
test('fund profit sources show the same-cutoff cost composition instead of only a fingerprint',async()=>{
 const f=await fixture(undefined,{profit:true});try{
  await act(async()=>f.host.querySelector('.asset-more-actions').open=true);await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));
  assert.match(f.host.querySelector('.fund-profit-sources').textContent,/剩余账面成本18 CNY/);
  assert.match(f.host.querySelector('.fund-profit-sources').textContent,/净值市值27 CNY/);
 }finally{await f.close()}
});
test('incomplete cost composition is not shown as a verified profit source',async()=>{
 const f=await fixture(op=>{if(op.action==='summary_read'){const value=report(op.query),p=profit(value);delete p.rows[0].basis.book_cost;return {summary:value,summary_fund_performance:p};}});
 try{assert.deepEqual([...f.host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent),['27','—','—','—']);}finally{await f.close()}
});
async function openProfitOrders(f){await act(async()=>f.host.querySelector('.asset-more-actions').open=true);await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));await f.click('查看计算订单');}
test('profit composition opens exact readonly orders and returns without a financial write',async()=>{
 const f=await fixture(undefined,{profit:true});try{
  await openProfitOrders(f);const dialog=f.host.querySelector('[aria-label="基金收益订单来源"]');assert.ok(dialog);assert.match(dialog.textContent,/确认金额18 CNY/);assert.match(dialog.textContent,/确认份额9/);
  assert.equal(f.calls.filter(c=>c.action==='fund_profit_order_sources').length,1);assert.ok(f.calls.every(c=>['summary_scope_view','summary_read','fund_orders_view','fund_profit_order_sources'].includes(c.action)));
  await f.click('返回收益来源');assert.equal(Boolean(f.host.querySelector('[aria-label="基金收益订单来源"]')),false);assert.match(f.host.querySelector('.fund-profit-sources').textContent,/剩余账面成本18 CNY/);
 }finally{await f.close()}
});
test('closing a pending profit order read discards its late response',async()=>{
 let finish;const f=await fixture(op=>op.action==='fund_profit_order_sources'?new Promise(resolve=>finish=()=>resolve(orderSources(op))):undefined,{profit:true});try{
  await openProfitOrders(f);assert.match(f.host.querySelector('[aria-label="基金收益订单来源"]').textContent,/正在读取订单来源/);await f.click('返回收益来源');await act(async()=>finish());assert.equal(Boolean(f.host.querySelector('[aria-label="基金收益订单来源"]')),false);
 }finally{await f.close()}
});
test('mismatched order source cannot appear as an empty result and retry uses the same summary',async()=>{
 let calls=0;const f=await fixture(op=>{if(op.action==='fund_profit_order_sources'){const value=orderSources(op);if(++calls===1)value.fund_profit_order_sources.summary_fingerprint='wrong';return value;}},{profit:true});try{
  await openProfitOrders(f);const dialog=f.host.querySelector('[aria-label="基金收益订单来源"]');assert.match(dialog.textContent,/订单来源读取失败/);assert.equal(dialog.textContent.includes('没有基金订单记录'),false);await f.click('重新读取订单来源');assert.match(dialog.textContent,/确认金额18 CNY/);const reads=f.calls.filter(c=>c.action==='fund_profit_order_sources');assert.equal(reads[0].summary,reads[1].summary);
 }finally{await f.close()}
});
test('profit order details preserve the amount mask and never reveal cross-owner rows',async()=>{
 const f=await fixture(undefined,{profit:true});try{
  await f.click('隐藏金额');await openProfitOrders(f);const dialog=f.host.querySelector('[aria-label="基金收益订单来源"]');assert.equal(dialog.textContent.includes('18 CNY'),false);assert.equal([...dialog.querySelectorAll('dd')].filter(e=>e.textContent.includes('••••')).length,5);
 }finally{await f.close()}
 const bad=await fixture(op=>{if(op.action==='fund_profit_order_sources'){const value=orderSources(op);value.fund_profit_order_sources.rows[0].order.owner='another-owner';return value;}},{profit:true});try{
  await openProfitOrders(bad);const dialog=bad.host.querySelector('[aria-label="基金收益订单来源"]');assert.match(dialog.textContent,/订单来源读取失败/);assert.equal(dialog.textContent.includes('18 CNY'),false);assert.equal(dialog.querySelectorAll('article').length,0);
 }finally{await bad.close()}
});
test('fund rows use the four approved indicators and the same-source profit values',async()=>{
 const f=await fixture(undefined,{profit:true});try{
  assert.deepEqual([...f.host.querySelectorAll('.confirmed-fund-scroll th')].map(e=>e.textContent),['基金名称 / 购买渠道','确认市值','估算市值','最新收益','持有收益','累计收益']);
  const cells=f.host.querySelectorAll('.confirmed-fund-scroll tbody td');assert.equal(fundCell(f,'持有收益').textContent,'9');assert.equal(fundCell(f,'累计收益').textContent,'9›');
 }finally{await f.close()}
});
test('a same-share changed cost or income never borrows profits from another captured projection',async()=>{
 for(const patch of [{book_cost:'19'},{realized_pnl:'1'},{cash_dividend_entitlement:'1'}]){
  const changed=structuredClone(holding);Object.assign(changed.projection.projection,patch);
  const f=await fixture(op=>op.action==='fund_orders_view'?Promise.resolve({fund_orders_view:{at_ms:Date.now(),holdings:[changed]}}):undefined,{profit:true});
  try{const cells=f.host.querySelectorAll('.confirmed-fund-scroll tbody td');assert.equal(cells[1].querySelector('strong').textContent,'27');assert.equal(fundCell(f,'持有收益').textContent,'—');assert.equal(fundCell(f,'累计收益').textContent,'—›');}finally{await f.close()}
 }
});
test('row native profits stay identified and masked while report-currency FX is unavailable',async()=>{
 const f=await fixture(op=>{if(op.action!=='summary_read')return;const value=report(op.query),p=profit(value);value.fund_portfolio.rows[0].converted={amount:null,rate:null,issue:'missing_fx'};p.held=null;p.cumulative=null;p.rows[0].converted_held={amount:null,rate:null,issue:'missing_fx'};p.rows[0].converted_cumulative={amount:null,rate:null,issue:'missing_fx'};return Promise.resolve({summary:value,summary_fund_performance:p});},{profit:true});
 try{const cells=f.host.querySelectorAll('.confirmed-fund-scroll tbody td');assert.match(cells[1].textContent,/CNY/);assert.equal(fundCell(f,'持有收益').textContent,'9');assert.equal(fundCell(f,'累计收益').textContent,'9›');await f.click('隐藏金额');assert.equal(cells[1].querySelector('strong').textContent,'••••');assert.equal(fundCell(f,'持有收益').textContent,'••••');assert.equal(fundCell(f,'累计收益').textContent,'••••›');}finally{await f.close()}
});
test('a real estimate response shows collection time and keeps market/profit unknown through detail and return',async()=>{
 const f=await fixture(op=>{if(op.action!=='summary_read')return;const r=report(op.query),row=r.fund_portfolio.rows[0];r.status='partial';r.total=null;row.value=null;row.nav={state:'estimate',nav:'3',collected_ms:r.query.known_ms-1000};row.converted=null;row.issues=[{code:'estimated_nav_not_complete'}];return Promise.resolve({summary:r});});
 try{
  const cells=f.host.querySelectorAll('.confirmed-fund-scroll tbody td');assert.equal(fundCell(f,'确认市值').textContent,'—CNY');assert.equal(fundCell(f,'估算市值').textContent,'—估算净值待核对');assert.equal(fundCell(f,'持有收益').textContent,'—');assert.equal(fundCell(f,'累计收益').textContent,'—›');
  await f.click('查看合成基金持仓');const detail=f.host.querySelector('[aria-label="当前范围持仓估值"]');assert.match(detail.textContent,/市值待核对/);assert.match(detail.textContent,/估算采集时间/);assert.equal(detail.textContent.includes('净值日期'),false);assert.match(detail.textContent,/— CNY/);assert.match(detail.textContent,/估算净值 3 CNY/);
  await f.click('返回基金持仓');assert.equal(fundCell(f,'确认市值').textContent,'—CNY');assert.equal(fundCell(f,'估算市值').textContent,'—估算净值待核对');assert.ok(f.calls.every(op=>['summary_scope_view','summary_read','fund_orders_view'].includes(op.action)));
 }finally{await f.close()}
});
test('reconciled net reinvestment appears once in cumulative profit, source composition and the shared mask',async()=>{
 const incomeHolding=structuredClone(holding);Object.assign(incomeHolding.projection.projection,{confirmed_shares:'110',book_cost:'225'});
 const f=await fixture(op=>{
  if(op.action==='fund_orders_view')return Promise.resolve({fund_orders_view:{at_ms:Date.now(),holdings:[incomeHolding]}});
  if(op.action!=='summary_read')return;const r=report(op.query);r.total='275';Object.assign(r.fund_portfolio.rows[0],{confirmed_shares:'110',value:'275',nav:{state:'official',nav:'2.5',nav_date_ms:r.query.at_ms-1000},converted:{amount:'275',rate:'1',issue:null}});
  const p=profit(r);p.held='50';p.cumulative='75';Object.assign(p.rows[0],{held:'50',cumulative:'75',converted_held:{amount:'50',rate:'1',issue:null},converted_cumulative:{amount:'75',rate:'1',issue:null},basis:{market_value:'275',book_cost:'225',realized:'0',cash_dividends:'0',pending_distribution:'0',reinvestment_income:'25'}});return Promise.resolve({summary:r,summary_fund_performance:p});
 },{profit:true});
 try{
  assert.deepEqual([...f.host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent),['275','—','50','75']);const cells=f.host.querySelectorAll('.confirmed-fund-scroll td');assert.equal(fundCell(f,'持有收益').textContent,'50');assert.equal(fundCell(f,'累计收益').textContent,'75›');
  await f.click('隐藏金额');await act(async()=>{f.host.querySelector('.asset-more-actions').open=true});await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));
  const source=f.host.querySelector('[aria-label="基金收益来源"]');const income=[...source.querySelectorAll('dl > div')].find(e=>e.querySelector('dt').textContent==='再投资分红净收入');assert.equal(income.querySelector('dd').textContent,'•••• CNY');
  await f.click('返回基金汇总');await f.click('显示金额');await act(async()=>{f.host.querySelector('.asset-more-actions').open=true});await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));assert.match(f.host.querySelector('[aria-label="基金收益来源"]').textContent,/再投资分红净收入25 CNY/);assertSourceMetric(f.host.querySelector('[aria-label="基金收益来源"]'),'累计收益','75CNY');
 }finally{await f.close()}
});
function periodProfit(r){
 const p=profit(r),to=r.fund_portfolio.rows[0].nav.nav_date_ms,period={from_ms:to-86400000,to_ms:to};p.version='fund-profit-components-v2';p.latest='3';p.latest_period=period;p.latest_issue='';
 Object.assign(p.rows[0],{latest:'3',latest_period:period,latest_issue:null,converted_latest:{amount:'3',rate:'1',issue:null},latest_basis:{from_fingerprint:'c'.repeat(64),to_fingerprint:'d'.repeat(64),from_cumulative:'6',to_cumulative:'9'}});return p;
}
test('latest profit and its own NAV date appear in summary, row, source arithmetic and the shared mask',async()=>{
 const f=await fixture(op=>{if(op.action!=='summary_read')return;const r=report(op.query);return Promise.resolve({summary:r,summary_fund_performance:periodProfit(r)});});
 try{
  assert.deepEqual([...f.host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent),['27','3','9','9']);assert.notEqual(f.host.querySelector('.fund-profit-date').textContent,'日期待核对');
  const latest=f.host.querySelector('[data-label="最新收益"]');assert.equal(latest.querySelector('strong').textContent,'3');assert.notEqual(latest.querySelector('small').textContent,'日期待核验');
  await f.click('隐藏金额');assert.equal(latest.querySelector('strong').textContent,'••••');await act(async()=>{f.host.querySelector('.asset-more-actions').open=true});await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));
  const source=f.host.querySelector('[aria-label="基金收益来源"]');assertSourceMetric(source,'最新收益','••••',true);assert.match(source.textContent,/期间累计收益•••• → •••• CNY/);
  await f.click('返回基金汇总');await f.click('显示金额');await act(async()=>{f.host.querySelector('.asset-more-actions').open=true});await f.click('来源与口径',f.host.querySelector('[aria-label="基金更多"]'));assert.match(f.host.querySelector('[aria-label="基金收益来源"]').textContent,/期间累计收益6 → 9 CNY/);
 }finally{await f.close()}
});
test('invalid latest dates, fingerprints or endpoint arithmetic never enter the current report',async()=>{
 for(const mutate of [p=>p.rows[0].latest_period.to_ms+=5000,p=>p.rows[0].latest_basis.from_fingerprint='bad',p=>p.rows[0].latest='4',p=>p.latest_period={from_ms:0,to_ms:1}]){
  const f=await fixture(op=>{if(op.action!=='summary_read')return;const r=report(op.query),p=periodProfit(r);mutate(p);return Promise.resolve({summary:r,summary_fund_performance:p});});
  try{assert.deepEqual([...f.host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent),['27','—','—','—']);assert.equal(f.host.querySelector('[data-label="最新收益"] strong').textContent,'—');}finally{await f.close()}
 }
});
test('funds with different reporting dates keep per-fund latest figures and no combined daily figure',async()=>{
 const second={...group,id:'second-group',account:'second-account',fund:'second-fund'},h2=structuredClone(holding);Object.assign(h2,{account:second.account,fund:second.fund,fund_name:'另一基金'});
 const f=await fixture(op=>{
  if(op.action==='fund_orders_view')return Promise.resolve({fund_orders_view:{at_ms:Date.now(),holdings:[holding,h2]}});
  if(op.action!=='summary_read')return;const r=report(op.query);r.fund_portfolio.scope={...scope,groups:[group,second]};const value=structuredClone(r.fund_portfolio.rows[0]);value.group=second;value.nav.nav_date_ms-=86400000;r.fund_portfolio.rows.push(value);r.total='54';
  const p=periodProfit(r),p2=structuredClone(p.rows[0]);p2.group_id=second.id;p2.latest_period={from_ms:p2.latest_period.from_ms-86400000,to_ms:p2.latest_period.to_ms-86400000};p.rows.push(p2);p.latest=null;p.latest_period=null;p.latest_issue='latest_dates_differ';p.held='18';p.cumulative='18';return Promise.resolve({summary:r,summary_fund_performance:p});
 });
 try{assert.equal(f.host.querySelectorAll('.confirmed-account-values strong')[1].textContent,'—');const rows=f.host.querySelectorAll('[data-label="最新收益"]');assert.equal(rows.length,2);assert.equal(rows[0].querySelector('strong').textContent,'3');assert.equal(rows[1].querySelector('strong').textContent,'3');assert.notEqual(rows[0].querySelector('small').textContent,rows[1].querySelector('small').textContent);}finally{await f.close()}
});
test('a later pending transaction does not erase a known dated period or borrow its old cost as current profit',async()=>{
 const pending=structuredClone(holding);pending.pending_orders=1;
 const f=await fixture(op=>{
  if(op.action==='fund_orders_view')return Promise.resolve({fund_orders_view:{at_ms:Date.now(),holdings:[pending]}});
  if(op.action!=='summary_read')return;const r=report(op.query),p=periodProfit(r);r.status='partial';r.total=null;r.fund_portfolio.rows[0].issues=[{code:'unconfirmed_order_at_cutoff'}];p.held=null;p.cumulative=null;Object.assign(p.rows[0],{basis:null,held:null,cumulative:null,converted_held:null,converted_cumulative:null});return Promise.resolve({summary:r,summary_fund_performance:p});
 });
 try{assert.deepEqual([...f.host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent),['—','3','—','—']);assert.equal(f.host.querySelector('[data-label="最新收益"] strong').textContent,'3');assert.equal(f.host.querySelector('[data-label="持有收益"]').textContent,'—');}finally{await f.close()}
});

test('holding detail exposes the same scoped profits, opens its exact calculation orders and returns with masking preserved',async()=>{
 const f=await fixture(undefined,{profit:true});f.host.className='investment-main';try{
  await f.click('查看合成基金持仓');const values=()=>[...f.host.querySelectorAll('.fund-holding-performance .workspace-record-fields strong')].map(e=>e.textContent);assert.deepEqual(values(),['27','—','9','9']);
  const open=f.host.querySelector('[aria-label="查看持仓计算订单"]');assert.ok(open);open.focus();f.host.scrollTop=177;await f.click('查看持仓计算订单');const dialog=f.host.querySelector('[aria-label="基金收益订单来源"]');assert.ok(dialog);assert.match(dialog.textContent,/确认金额18 CNY/);const read=f.calls.find(o=>o.action==='fund_profit_order_sources'),source=f.calls.find(o=>o.action==='summary_read');assert.equal(read.group_id,group.id);assert.equal(read.summary.query.at_ms,source.query.at_ms);assert.equal(read.summary.fingerprint,'b'.repeat(64));await f.click('返回持仓详情');await act(async()=>{await new Promise(r=>setTimeout(r,30))});assert.equal(!!f.host.querySelector('[aria-label="基金收益订单来源"]'),false);assert.equal(f.host.scrollTop,177);assert.equal(document.activeElement===open,true);
  await f.click('隐藏金额');assert.deepEqual(values(),['••••','••••','••••','••••']);open.focus();await f.click('查看持仓计算订单');assert.match(f.host.querySelector('[aria-label="基金收益订单来源"]').textContent,/确认金额•••• CNY/);await f.click('返回持仓详情');await f.click('返回基金持仓');assert.equal(f.host.querySelectorAll('.confirmed-fund-scroll tbody tr').length,1);assert.ok(f.calls.every(o=>['summary_scope_view','summary_read','fund_orders_view','fund_profit_order_sources'].includes(o.action)));
 }finally{await f.close()}
});


test('leaving a holding while its calculation orders are reading cannot restore an old scroll or accept the late page',async()=>{
 let finish;const f=await fixture(o=>o.action==='fund_profit_order_sources'?new Promise(resolve=>finish=()=>resolve(orderSources(o))):undefined,{profit:true});f.host.className='investment-main';try{await f.click('查看合成基金持仓');const open=f.host.querySelector('[aria-label="查看持仓计算订单"]');open.focus();f.host.scrollTop=177;await f.click('查看持仓计算订单');assert.ok(f.host.querySelector('[aria-label="基金收益订单来源"]'));await f.render(false);f.host.scrollTop=311;await act(async()=>{finish();await new Promise(r=>setTimeout(r,30))});assert.equal(!!f.host.querySelector('[aria-label="基金收益订单来源"]'),false);assert.equal(f.host.scrollTop,311);assert.equal(f.calls.filter(o=>o.action==='fund_profit_order_sources').length,1);}finally{await f.close()}
});
