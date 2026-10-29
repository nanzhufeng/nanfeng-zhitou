import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {AssetOverview} from '../src/AssetOverview';
import type {CurrencyReport} from '../src/CurrencySummaryPanel';
import type {ReturnFrozen} from '../src/PortfolioReturnsPanel';
import type {LedgerResponse} from '../src/Ledger';
const at=Date.UTC(2026,9,15,8),from=Date.UTC(2026,8,15,8);
// Isolated layout fixture. This module is DEV-only and never a production source.
const report:CurrencyReport={query:{currency:'CNY',at_ms:at,known_ms:at,market_offset:480,market_max_age:300000,fx_max_age:300000,valuation_policy:'trade_date_v2'},fingerprint:'isolated-analysis-source',total:'328640.25',status:'complete_estimate',rows:[{account:'isolated-a',label:'本地证券账户',currency:'USD',cash:'2500.00',holdings:'36000.00',converted_cash:null,converted_holdings:null,issues:[]},{account:'isolated-b',label:'本地基金账户',currency:'CNY',cash:'12000.00',holdings:null,converted_cash:null,converted_holdings:null,issues:['missing_quote']}]};
const periods:ReturnFrozen[]=[{id:'isolated-period-one',created_ms:at,report:{fingerprint:'isolated-return-source',draft:{query:{from_ms:from,summary:report.query},choices:[],points:[],reviewed:true,approximate_requested:false,reason:'人工核对'},sources:{opening:{...report,query:{...report.query,at_ms:from}},closing:report,flows:[],issues:[],fingerprint:'isolated-return-input'},result:{version:'v1',money_pnl:'8640.25',external_total:'0',twr:{status:'certified',numerator:'864025',denominator:'10000000',interval:{lower:'0.0864025',upper:'0.0864025'}},xirr:{status:{status:'not_available',reason:'missing_source'},algorithm:'',day_basis:''},approximate:null,issues:[]}}}];
async function read(operation:Record<string,unknown>):Promise<LedgerResponse>{
 if(operation.action==='summary_history')return {summary_history:[{id:'isolated-asset-one',created_ms:at,report}]} as LedgerResponse;
 if(operation.action==='portfolio_return_history_page')return {portfolio_return_history:periods} as LedgerResponse;
 if(operation.action==='read')return {snapshot:{account:{id:operation.account,currency:operation.account==='isolated-a'?'USD':'CNY'},as_of_ms:at,securities:[],view:{cash:'0',cash_fact_balance:'0',positions:[]}}} as unknown as LedgerResponse;
 throw Error('此隔离检查未提供该来源');
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="portfolio"><AssetOverview owner="isolated-analysis-layout" current={report} currency="CNY" assets={report.total} liabilities={null} netAssets={null} sourceStatus="本机已确认范围" request={read}/></PreviewShell>);
