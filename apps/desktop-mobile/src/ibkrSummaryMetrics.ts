import {sumStatementAmounts} from './brokerStatement';
import {quotient} from './brokerDisplayNumbers';
import {valuationMoney} from './brokerQuoteValuation';
import type {IbkrScreenshot} from './ibkrScreenshot';

export type IbkrReportCash={account:string;currency:string;amount:string;date:string};
/** Account balances and holding performance retain their own source and scope. */
export function ibkrSummaryMetrics(s:IbkrScreenshot,reportCash?:IbkrReportCash){
 const a=s.account_summary;
 const performance=s.performance;
 const complete=!!performance&&performance.positions.length===s.positions.length
  &&new Set(performance.positions.map(p=>p.symbol)).size===s.positions.length
  &&s.positions.every(p=>performance.positions.some(row=>row.symbol===p.symbol));
 const accountDay=a?.day_profit!==undefined&&!(s.source_date&&a.source_date&&s.source_date>a.source_date);
 const today=accountDay?a.day_profit:complete?sumStatementAmounts(performance!.positions.map(p=>p.day_profit)):undefined;
 const todayLabel=accountDay?'今日盈亏':complete?'持仓今日盈亏':'今日盈亏';
 const todayRate=accountDay?a.day_percent:undefined;
 const todaySource=!accountDay&&complete?`持仓截图 ${s.source_date??''} ${performance!.source_time}`.replace(/\s+/g,' ').trim():undefined;
 const matchingCash=reportCash?.account===s.account&&reportCash.currency===s.currency&&s.source_date!==null&&reportCash.date===s.source_date?reportCash:undefined;
 const useAccountCash=a?.cash_balance!==undefined&&a.source_date!==null&&a.source_date===s.source_date;
 const cash=useAccountCash?a.cash_balance:matchingCash?.amount;
 const cashDate=useAccountCash?a.source_date:matchingCash?.date;
 const historicalCash=!!cashDate&&(!s.source_date||cashDate<s.source_date);
 const cashLabel=cashDate?`${historicalCash?'历史现金':'现金'}（${cashDate}）`:'现金';
 // A computed exposure ratio is only comparable when NAV and the complete
 // long-only screenshot holdings share one timestamp. Never infer cash/margin.
 const aligned=!!a&&s.source_date!==null&&a.source_date===s.source_date&&a.source_time===s.source_time;
 const covered=aligned&&a.securities_value!==undefined&&valuationMoney(a.securities_value)===valuationMoney(s.securities_value)
  &&valuationMoney(sumStatementAmounts(s.positions.map(p=>p.market_value)))===valuationMoney(s.securities_value);
 const computed=covered?quotient(s.securities_value,a.net_asset):undefined;
 const leverage=a?.leverage??computed,leverageEstimated=a?.leverage===undefined&&computed!==undefined;
 return {today,todayLabel,todayRate,todaySource,cash,cashLabel,leverage,leverageEstimated};
}
