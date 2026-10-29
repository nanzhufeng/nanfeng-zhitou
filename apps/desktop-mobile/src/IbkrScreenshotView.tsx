import {ibkrSummaryMetrics,type IbkrReportCash} from './ibkrSummaryMetrics';
import type {ReactNode} from 'react';
import type {IbkrScreenshot} from './ibkrScreenshot';
import {BrokerAssetSummary} from './BrokerAssetSummary';
import {BrokerHoldingsTable} from './BrokerHoldingsTable';
export function IbkrScreenshotView({snapshot:s,masked,onMask,actions,reportCash}:{snapshot:IbkrScreenshot;reportCash?:IbkrReportCash;masked:boolean;onMask:()=>void;actions:ReactNode}){
 const a=s.account_summary,metrics=ibkrSummaryMetrics(s,reportCash);
 return <div className="confirmed-broker-page" aria-label="盈透资产工作区"><BrokerAssetSummary accountSummary={a} totalLabel={a?"盈透账户总值":"盈透证券市值"} total={a?.net_asset??s.securities_value} {...metrics} holdings={s.securities_value} principal={s.principal.amount} currency={s.currency} profit={s.holding_profit} profitLabel="持仓浮动盈亏" scopeLabel="" todaySource={undefined} masked={masked} onMask={onMask} actions={actions}/><BrokerHoldingsTable summary={a?<div className="broker-observation-heading"><span>{s.currency} {masked?'••••':s.securities_value}</span></div>:undefined} masked={masked} rows={s.positions.map(p=>{const performance=s.performance?.positions.find(row=>row.symbol===p.symbol);return {id:p.symbol,symbol:p.symbol,name:p.name,venue:'US',currency:s.currency,quantity:p.quantity,marketValue:p.market_value,price:p.price,averageCost:p.average_cost,cost:'—',profit:p.profit,profitPercent:p.profit_percent,today:performance?.day_profit??'—',todayPercent:performance?.day_percent,todayDetail:performance?'另一张截图 '+s.performance!.source_time:undefined,weight:performance?.reported_weight_percent??'—',weightDetail:performance?'原截图占比，分母未提供':undefined}})}/></div>;
}
