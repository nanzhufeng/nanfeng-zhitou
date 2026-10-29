import {sumStatementAmounts} from './brokerStatement';
import type {IbkrScreenshot} from './ibkrScreenshot';

export type IbkrReportCash={account:string;currency:string;amount:string;date:string};
/** Account balances and holding performance retain their own source and scope. */
export function ibkrSummaryMetrics(s:IbkrScreenshot,reportCash?:IbkrReportCash){
 const a=s.account_summary;
 const performance=s.performance;
 const complete=!!performance&&performance.positions.length===s.positions.length
  &&new Set(performance.positions.map(p=>p.symbol)).size===s.positions.length
  &&s.positions.every(p=>performance.positions.some(row=>row.symbol===p.symbol));
 const accountDay=a?.day_profit!==undefined;
 const today=accountDay?a.day_profit:complete?sumStatementAmounts(performance!.positions.map(p=>p.day_profit)):undefined;
 const todayLabel=accountDay?'今日盈亏':complete?'持仓今日盈亏':'今日盈亏';
 const todayRate=accountDay?a.day_percent:undefined;
 const todaySource=!accountDay&&complete?`持仓截图 ${s.source_date??''} ${performance!.source_time}`.replace(/\s+/g,' ').trim():undefined;
 const matchingCash=reportCash?.account===s.account&&reportCash.currency===s.currency?reportCash:undefined;
 const useAccountCash=a?.cash_balance!==undefined&&!(matchingCash&&a.source_date&&matchingCash.date>a.source_date);
 const cash=useAccountCash?a.cash_balance:matchingCash?.amount;
 const cashLabel=useAccountCash?'现金':matchingCash?`现金（${matchingCash.date}）`:'现金';
 return {today,todayLabel,todayRate,todaySource,cash,cashLabel};
}
