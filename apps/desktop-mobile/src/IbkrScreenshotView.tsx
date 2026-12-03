import {holdingProfitTotal} from './holdingProfitTotal';
import {HoldingsCurrencySummary} from './HoldingsCurrencySummary';
import {ibkrMarketAccount,marketUpdateLabel} from './accountMarketValuation';
import {quotient} from './brokerDisplayNumbers';
import type {useSnapshotQuotes} from './useSnapshotQuotes';
import {valuationMoney} from './brokerQuoteValuation';
import {ibkrSummaryMetrics,type IbkrReportCash} from './ibkrSummaryMetrics';
import type {ReactNode} from 'react';
import type {IbkrScreenshot} from './ibkrScreenshot';
import {BrokerAssetSummary} from './BrokerAssetSummary';
import {BrokerHoldingsTable} from './BrokerHoldingsTable';
export function IbkrScreenshotView({snapshot:s,masked,onMask,actions,reportCash,market}:{snapshot:IbkrScreenshot;market?:ReturnType<typeof useSnapshotQuotes>;reportCash?:IbkrReportCash;masked:boolean;onMask:()=>void;actions:ReactNode}){
 const a=s.account_summary,metrics=ibkrSummaryMetrics(s,reportCash),projected=ibkrMarketAccount(s,market);
 const updated=[s.source_date?`${s.source_date} ${s.source_time}`:null,a?.source_date?`${a.source_date} ${a.source_time}`:null].filter((v):v is string=>v!==null).sort().at(-1);
 const updateLabel=`更新 ${updated?(updated.startsWith(String(new Date().getFullYear()))?updated.slice(5):updated):a?.source_time??s.source_time}`;
 const rows=s.positions.map(p=>{const performance=s.performance?.positions.find(row=>row.symbol===p.symbol),q=market?.rows.find(row=>row.symbol===p.symbol),live=q?.state==='priced'?q:undefined;return {id:p.symbol,symbol:p.symbol,name:p.name,venue:'US',currency:s.currency,quantity:p.quantity,marketValue:live?.marketValue??p.market_value,price:live?.quote?.price??p.price,priceDetail:live?.quote?live.quote.source+' · '+live.quote.time:'资料价格',averageCost:p.average_cost,cost:'—',profit:live?.unrealized??p.profit,profitPercent:live?.profitPercent??p.profit_percent,today:live?(live.priceMovement??'—'):(performance?.day_profit??'—'),todayPercent:live?live.todayPercent:performance?.day_percent,todayDetail:live?.quote?'按已确认持仓与昨收估算 · '+live.quote.time:performance?'另一张截图 '+s.performance!.source_time:undefined,weight:projected.estimated&&live?.marketValue&&Number(projected.total)>0?(quotient(live.marketValue,projected.total,true)??'—'):performance?.reported_weight_percent??'—',weightDetail:projected.estimated?'持仓市值 / 账户估值':performance?'原截图占比，分母未提供':undefined}});
 const holdingsProfit=holdingProfitTotal(rows,s.currency);
 return <div className="confirmed-broker-page" aria-label="盈透资产工作区"><BrokerAssetSummary accountSummary={projected.summary} totalLabel={a?"盈透账户":"盈透证券市值"} total={projected.total} {...metrics} cashLabel={projected.netCashDerived?"净现金":metrics.cashLabel} cash={projected.summary?.cash_balance??metrics.cash} {...(market?{today:projected.today,todayRate:projected.todayRate,todayLabel:"持仓今日盈亏"}:{})} {...(projected.estimated?{leverage:projected.leverage,leverageEstimated:true}:{})} holdings={projected.securities} principal={s.principal.amount} currency={s.currency} profit={holdingsProfit} profitLabel="持仓浮动盈亏" scopeLabel={marketUpdateLabel(projected,updateLabel)} todaySource={undefined} masked={masked} onMask={onMask} actions={actions}/><BrokerHoldingsTable summary={<HoldingsCurrencySummary currency={s.currency} value={market?.totals[s.currency]??s.securities_value} showProfit profit={holdingsProfit} masked={masked}/>} masked={masked} rows={rows}/>{projected.reason&&<p role="status">{projected.reason}</p>}</div>;
}
