import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {FundAssetWorkspace} from '../src/FundAssetWorkspace';
import {FundSummaryPanel} from '../src/FundSummaryPanel';
import {FundHoldingsPanel,type FundHolding} from '../src/FundHoldingsPanel';
import {AssetSourceNavigationContext} from '../src/AssetSourceContext';
import type {CurrencyReport} from '../src/CurrencySummaryPanel';
import type {PortfolioScope,FundGroup,ScopePreview} from '../src/FundPortfolioScopePanel';
import type {LedgerResponse} from '../src/Ledger';
// Isolated DEV read fixture; production never imports this module.
const fixtureAudit={actions:[] as string[],reports:[] as {value:CurrencyReport;before:string}[]};
Object.assign(window,{__fundReadingAudit:fixtureAudit});
const latestMode=new URLSearchParams(location.search).get('latest')==='1';
const incomeMode=new URLSearchParams(location.search).get('income')==='reinvest';
const market=incomeMode?'275':'27',held=incomeMode?'50':'9',cumulative=incomeMode?'75':'9',cost=incomeMode?'225':'18';
const group:FundGroup={id:'isolated-group',account:'isolated-account',catalog:'isolated-catalog',fund:'isolated-fund',label:'合成基金',fund_code:'SYN',anchor:'isolated-source',explicit_account:true};
const scope:PortfolioScope={id:'isolated-scope',owner:'isolated-owner',label:'本人基金范围',groups:[group],cash_accounts:[],reason:'本人选择',confirmed_ms:1};
const holding:FundHolding={owner:scope.owner,account:group.account,account_label:'本地基金账户',platform:'southern',catalog:group.catalog,fund:group.fund,fund_name:'合成基金',fund_code:'SYN',currency:'CNY',orders:['isolated-order'],pending_orders:0,projection:{state:'ready',projection:{confirmed_shares:'9',book_cost:'18',realized_pnl:'0',cash_dividend_entitlement:'0',confirmed_nav:'2',nav_date_ms:Date.now()-86400000,input_fingerprint:'isolated-order-source',version:'fund-moving-average-v2'}}};
if(incomeMode)Object.assign(holding.projection.projection!,{confirmed_shares:'110',book_cost:'225',confirmed_nav:'2.5'});
const scopes:PortfolioScope[]=[scope];let prepared:ScopePreview|null=null;
async function request(op:Record<string,unknown>):Promise<LedgerResponse>{
 fixtureAudit.actions.push(String(op.action));
 if(op.action==='summary_scope_view')return {summary_scope_inventory:{cash:[],groups:[{group,sources:['isolated-source']}],scopes:[...scopes]}} as LedgerResponse;
 if(op.action==='fund_orders_view')return {fund_orders_view:{at_ms:Date.now(),holdings:[holding]}} as LedgerResponse;
 if(op.action==='summary_scope_prepare'){const draft=op.draft as ScopePreview['draft'];if(draft.groups.length!==1||draft.groups[0]!==group.id||draft.cash_accounts.length)throw Error('此隔离夹具仅提供一项本人基金');prepared={id:'isolated-scope-new',draft,groups:[group],input_fingerprint:'isolated-scope-source'};return {summary_scope_preview:prepared} as LedgerResponse;}
 if(op.action==='summary_scope_finish'){if(!prepared||op.token!==prepared.id)throw Error('预览不匹配');if(op.publish){if(op.confirmed!==true)throw Error('未确认');if(!scopes.some(s=>s.id===prepared!.id))scopes.push({...scope,id:prepared.id,label:prepared.draft.label,reason:prepared.draft.reason,groups:prepared.groups,cash_accounts:prepared.draft.cash_accounts});}prepared=null;return {} as LedgerResponse;}
 if(op.action==='summary_read'){
  const requested=op.query as CurrencyReport['query'],query={...requested,known_ms:requested.known_ms||requested.at_ms},sameCurrency=query.currency==='CNY';const selectedScope=scopes.find(s=>s.id===query.fund_scope?.id);if(!selectedScope)throw Error('范围未找到');
  const summary={query,fingerprint:'b'.repeat(64),status:sameCurrency?'complete_estimate':'partial',total:sameCurrency?market:null,rows:[],fund_portfolio:{scope:selectedScope,excluded_cash:[],excluded_groups:[],nav_max_age_ms:604800000,rows:[{group,sources:['1'.repeat(32)],currency:'CNY',confirmed_shares:incomeMode?'110':'9',value:market,nav:{state:'official',observation_id:'1'.repeat(32),nav:incomeMode?'2.5':'3',nav_date_ms:query.at_ms-1000,disclosure_date_ms:query.at_ms-500},converted:sameCurrency?{amount:market,rate:'1',issue:null}:null,issues:[]}]}};
  if(new URLSearchParams(location.search).get('nav')==='unknown'){summary.fund_portfolio.rows[0].nav={state:'unknown'} as typeof summary.fund_portfolio.rows[0]['nav'];}
  if(new URLSearchParams(location.search).get('nav')==='foreign')summary.fund_portfolio.scope={...selectedScope,owner:'another-owner'};
  fixtureAudit.reports.push({value:summary as CurrencyReport,before:JSON.stringify(summary)});
  if(new URLSearchParams(location.search).get('nav')==='estimate')return {summary:{...summary,status:'partial',total:null,fund_portfolio:{...summary.fund_portfolio,rows:summary.fund_portfolio.rows.map(row=>({...row,value:null,nav:{state:'estimate',observation_id:'1'.repeat(32),nav:'3',collected_ms:query.at_ms-1000},converted:null,issues:[{code:'estimated_nav_not_complete',order:null,known_amount:null}]}))}}} as LedgerResponse;
  const result={summary,summary_fund_performance:{version:'fund-profit-components-v1',summary_fingerprint:summary.fingerprint,currency:query.currency,at_ms:query.at_ms,known_ms:query.known_ms,held:sameCurrency?held:null,cumulative:sameCurrency?cumulative:null,latest:null,latest_issue:'period_comparison_not_read',rows:[{group_id:group.id,currency:'CNY',projection_fingerprint:'a'.repeat(64),basis:{market_value:market,book_cost:cost,realized:'0',cash_dividends:'0',pending_distribution:'0',reinvestment_income:incomeMode?'25':'0'},nav_date_ms:query.at_ms-1000,held,cumulative,converted_held:{amount:sameCurrency?held:null,rate:sameCurrency?'1':null,issue:sameCurrency?null:'missing_fx'},converted_cumulative:{amount:sameCurrency?cumulative:null,rate:sameCurrency?'1':null,issue:sameCurrency?null:'missing_fx'},issues:sameCurrency?[]:['profit_fx_unavailable']}]}} as LedgerResponse;
  if(latestMode){
   const p=result.summary_fund_performance!,to=summary.fund_portfolio.rows[0].nav.nav_date_ms,period={from_ms:to-86400000,to_ms:to};p.version='fund-profit-components-v2';p.latest=p.cumulative;p.latest_period=period;p.latest_issue=sameCurrency?'':'period_fx_unavailable';
   for(const row of p.rows)Object.assign(row,{latest:row.cumulative,latest_period:period,latest_issue:null,converted_latest:row.converted_cumulative,latest_basis:{from_fingerprint:'c'.repeat(64),to_fingerprint:'d'.repeat(64),from_cumulative:'0',to_cumulative:row.cumulative}});
  }
  return result;
 }
 if(op.action==='fund_profit_order_sources'){
  const summary=op.summary as CurrencyReport,offset=Number(op.offset),total=incomeMode?2:new URLSearchParams(location.search).get('orders')==='21'?21:1;
  const rows=Array.from({length:total},(_,i)=>{const id=(100+i).toString(16).padStart(32,'0'),time=latestMode?(i?summary.query.at_ms-1001:summary.query.at_ms-86401001):summary.query.at_ms-10000+i*10;return {order:{id,owner:scope.owner,account:group.account,catalog:group.catalog,fund:group.fund,currency:'CNY',kind:incomeMode&&i?'reinvest_dividend':'opening_position',requested_amount:incomeMode?(i?'25':'200'):'18',requested_shares:incomeMode?(i?'10':'100'):'9',order_date_ms:time,source_fingerprint:(200+i).toString(16).padStart(64,'0'),reverses:!incomeMode&&i?(99+i).toString(16).padStart(32,'0'):null},confirmations:[{id:(300+i).toString(16).padStart(32,'0'),order_id:id,confirmed_shares:incomeMode?(i?'10':'100'):'9',confirmed_value:incomeMode?(i?'25':'200'):'18',confirmed_nav:incomeMode&&i?'2.5':'2',confirmation_date_ms:time+1,nav_date_ms:latestMode?(i?summary.query.at_ms-1000:summary.query.at_ms-86401000):summary.query.at_ms-86400000,disclosure_date_ms:time+2,evidence_fingerprint:(400+i).toString(16).padStart(64,'0'),official:true}],lifecycle:'confirmed'};});
  return {fund_profit_order_sources:{summary_fingerprint:summary.fingerprint,group_id:String(op.group_id),at_ms:summary.query.at_ms,known_ms:summary.query.known_ms,offset,total,next_offset:offset+20<total?offset+20:null,rows:rows.slice(offset,offset+20)}} as LedgerResponse;
 }
 if(op.action==='summary_history')return {summary_history:[]} as LedgerResponse;
 if(op.action==='portfolio_return_history_page')return {portfolio_return_history:[]} as LedgerResponse;
 throw Error('此隔离阅读检查未提供该来源');
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="funds"><AssetSourceNavigationContext.Provider value={source=>window.location.assign(`/design/${source==='funds'?'fund-reading':source==='ibkr'?'assets-ibkr':'assets-eastmoney'}.html`)}><FundAssetWorkspace active holdings={<FundHoldingsPanel embedded active revision={0} request={request}/>} summary={(showSources,onBack)=><FundSummaryPanel active revision={0} owner={scope.owner} request={request} scopeRequest={request} readonly={false} showSources={showSources} onBack={onBack}/>} confirmation={null} reconciliation={null} exposure={null}/></AssetSourceNavigationContext.Provider></PreviewShell>);
