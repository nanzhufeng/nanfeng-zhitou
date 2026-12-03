import {useState,type ReactNode} from 'react';
import {ActivitySourceHistory} from './ActivitySourceHistory';
import type {ActivityMonth} from './accountAnalysis';
import {AnalysisMoney} from './AnalysisMoney';
import {AnalysisDisclosure} from './AnalysisDisclosure';

type Props = {months: ActivityMonth[]; rangeControl?:ReactNode; masked: boolean; show: (value?: string | null) => string};

function Month({month, masked, show}: Omit<Props, 'months'> & {month: ActivityMonth}) {
 const [open,setOpen]=useState(false);
 const {period,currency,reported_twr_percent_text,reported_twr_percent,nav,source_history}=month.report;
 const closing=nav.Total.closing;
 const opening=nav.Total.opening;
 return <details className="analysis-secondary analysis-month" onToggle={event=>setOpen(event.currentTarget.open)}>
  <AnalysisDisclosure>
   <span>{period}</span>
   <strong><AnalysisMoney amount={masked?'••••':reported_twr_percent_text??reported_twr_percent+'%'} change={masked?undefined:reported_twr_percent}/></strong>
   <span>{closing!=null&&<AnalysisMoney amount={show(closing)} currency={currency}/>}</span>
  </AnalysisDisclosure>
  <dl className="analysis-metrics">
   {opening!=null&&<div><dt>月初净资产</dt><dd><AnalysisMoney amount={show(opening)} currency={currency}/></dd></div>}
  </dl>
  {open&&source_history&&<ActivitySourceHistory history={source_history} masked={masked} show={show}/>}
 </details>;
}

export function ActivityMonthlyHistory({months,masked,show,rangeControl}:Props){
 if(!months.length&&!rangeControl)return null;
 return <details className="analysis-card analysis-monthly-history" aria-label="月报">
  <AnalysisDisclosure>月报</AnalysisDisclosure>
  <div className="analysis-monthly-body">
   {rangeControl&&<div className="analysis-month-range-row">{rangeControl}</div>}
   {months.length>0&&<div className="analysis-month-columns"><span>月份</span><span>收益率</span><span>月末净资产</span></div>}
   {[...months].sort((a,b)=>b.report.period.localeCompare(a.report.period)).map(month=>
    <Month key={month.raw_id} month={month} masked={masked} show={show}/>)}
  </div>
 </details>;
}
