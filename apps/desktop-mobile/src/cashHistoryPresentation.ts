import type {CashHistory} from './cashQualityRead';
import type {FinancialPlotPoint} from './FinancialHistoryPlot';
export function cashHistoryPresentation(history:CashHistory|null,years:string){
 const from=(years==='3年'?history?.three_year_from:history?.from)??'';
 const points=history?.points.filter(p=>p.outcome.period_end>from)??[];
 const rows=points.map((p,i)=>{
  const o=p.outcome,previous=points[i-1]?.outcome,last=o.inputs.at(-1);
  const periodGap=!!previous&&(!last||Date.parse(last.period.start)!==Date.parse(previous.period_end)+86400000);
  return {date:o.period_end,status:o.status,periodGap,revenue:o.values?.revenue??null,capex:o.values?.cash_capex??null,operating:o.values?.operating??null,freeCash:o.values?.free_cash??null,income:o.series.income_comparable?o.values?.net_income??null:null,incomeComparable:o.series.income_comparable,shares:o.values?.diluted_shares??null,sourceCount:o.inputs.length};
 });
 const amounts:FinancialPlotPoint[]=rows.map(r=>({date:r.date,gapBefore:r.periodGap,values:[r.operating,r.freeCash,r.income]}));
 const revenueCapex:FinancialPlotPoint[]=rows.map(r=>({date:r.date,gapBefore:r.periodGap,values:[r.revenue,r.capex]}));
 const shares:FinancialPlotPoint[]=rows.map(r=>({date:r.date,gapBefore:r.periodGap,values:[r.shares]}));
 return {from,to:history?.to??'',currency:points[0]?.outcome.series.currency??'',rows,amounts,revenueCapex,shares};
}
