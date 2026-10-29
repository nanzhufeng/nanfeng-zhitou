import './fund-holding-performance.css';
import type {CurrencyReport} from './CurrencySummaryPanel';
import type {FundHolding} from './FundHoldingsPanel';
import type {FundProfit} from './fundProfitRead';
import {fundHoldingValue,fundHoldingProfit} from './fundSummaryRead';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
export function FundHoldingPerformance({holding,report,performance,masked,onOrders}:{holding:FundHolding;report:CurrencyReport|null|undefined;performance:FundProfit|null|undefined;masked:boolean;onOrders?:()=>void}){
 const valuation=fundHoldingValue(report,holding),profit=fundHoldingProfit(report,holding,performance);
 const label=valuation.confirmed!==undefined?'确认市值':valuation.estimated!==undefined?'估算市值':valuation.observedAt!==undefined?'市值待核对':'市值';
 const metric=(value:string|undefined)=><><strong>{masked?'••••':value??'—'}</strong> {holding.currency}</>;
 return <section className="fund-holding-valuation fund-holding-performance" aria-label="当前范围持仓估值"><h3>{holding.fund_name??'基金名称未提供'}</h3><WorkspaceRecordFields metrics rows={[[label,metric(valuation.confirmed??valuation.estimated)],["最新收益",<>{metric(profit.latest)}<small className="fund-profit-date">{profit.latestDate??'日期待核对'}</small></>],["持有收益",metric(profit.held)],["累计收益",metric(profit.cumulative)]]}/>
 {valuation.at!==undefined&&<><p>{valuation.scope}{valuation.estimatedNav!==undefined&&<> · 估算净值 {masked?'••••':valuation.estimatedNav} {holding.currency}</>} · {valuation.observedAt!==undefined?<>估算采集时间 {new Date(valuation.observedAt).toLocaleString('zh-CN')}</>:<>净值日期 {valuation.navDate===undefined?'待核对':new Date(valuation.navDate).toLocaleDateString('zh-CN')}</>}</p><small>估值截至 {new Date(valuation.at).toLocaleString('zh-CN')}</small></>}
 <WorkspaceFormActions><button type="button" aria-label="查看持仓计算订单" disabled={!onOrders} onClick={event=>{event.currentTarget.focus({preventScroll:true});onOrders?.();}}>查看计算订单</button></WorkspaceFormActions></section>;
}
