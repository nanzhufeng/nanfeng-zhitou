import {GrossMarginHistory} from './GrossMarginHistory';
import {GrossMarginValue} from './GrossMarginValue';
import {OperatingMarginValue} from './OperatingMarginValue';
import {useLayoutEffect,useRef,type ReactNode} from 'react';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {useReportedFinancials} from './useReportedFinancials';
import {cashSeriesKey,type CashApplicability,type CashPeriod} from './cashQualityRead';
import {financialReadStatusNames} from './reportedFinancialsRead';
import {FinancialSupplementRecord} from './FinancialSupplementRecord';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {ResearchSelect} from './ResearchSelect';
import {earningsAccountingLabel} from './earningsSourceLabels';
const periods=['年度','独立季度','累计期间'],kinds:CashPeriod['kind'][]=['annual','independent_quarter','year_to_date'];
export function ReportedFinancialMetrics({namespace,entry,data,active,related}:{related?:(read:ReturnType<typeof useReportedFinancials>)=>ReactNode;namespace:string;entry:OrdinarySecurity;data:OrdinaryOverviewData;active:boolean}){
 const read=useReportedFinancials(namespace,entry,data,active),result=read.saved?.result;
 const options=useRef<HTMLDetailsElement>(null),selected=useRef<HTMLElement>(null),feedback=useRef<HTMLParagraphElement>(null),seen=useRef(new WeakSet<object>());
 useLayoutEffect(()=>{if(read.candidates.length>1&&!read.series&&options.current)options.current.open=true},[read.candidates.length,read.series]);
 useLayoutEffect(()=>{if(!read.saved||seen.current.has(read.saved))return;seen.current.add(read.saved);if(!active)return;const target=selected.current??feedback.current,main=target?.closest<HTMLElement>('.investment-main');if(main&&target){const bar=main.querySelector('.investment-topbar');main.scrollTop+=target.getBoundingClientRect().top-main.getBoundingClientRect().top-(bar?.getBoundingClientRect().height??0)-16;}((target?.querySelector('h4')??target) as HTMLElement|null)?.focus({preventScroll:true});},[read.saved,active]);
 return <section className="reported-financials workspace-form-layout" aria-label="已披露财报指标"><h3>已披露财报指标</h3>
  <WorkspaceSectionTabs label="披露财报期间" items={periods} value={periods[kinds.indexOf(read.values.kind)]} onChange={label=>read.setValues({kind:kinds[periods.indexOf(label)],series:'',end:''})} secondary/>
  <p className="reported-financial-selection">{periods[kinds.indexOf(read.values.kind)]} · {read.values.end||'未选择期间'} · {read.series?.currency??'未选择口径'}</p>
  <details ref={options}><WorkspaceDisclosureSummary>选择口径与时点</WorkspaceDisclosureSummary>
  <WorkspaceFormSection title="报表口径与期间"><label>财报口径<ResearchSelect label="披露财报口径" value={read.series?cashSeriesKey(read.series):''} onValueChange={value=>read.setValues({series:value,end:''})}><option value="">选择财报口径</option>{read.candidates.map(s=><option key={cashSeriesKey(s)} value={cashSeriesKey(s)}>{s.currency} · {s.provider} · {s.accounting_basis==='reported'?'原件披露口径':earningsAccountingLabel(s.accounting_basis)}</option>)}</ResearchSelect></label><label>期间结束日<ResearchSelect label="披露财报期间结束日" value={read.values.end} onValueChange={end=>read.setValues({end})}><option value="">选择结束日</option>{read.ends.map(end=><option key={end} value={end}>{end}</option>)}</ResearchSelect></label></WorkspaceFormSection>
  <WorkspaceFormSection title="查询时间（UTC）"><label>资料时点<WorkspaceDateTimeField aria-label="披露财报资料时点（UTC）" type="datetime-local" step="0.001" value={read.values.asof} onChange={e=>read.setValues({asof:e.target.value})}/></label><label>知识时点<WorkspaceDateTimeField aria-label="披露财报知识时点（UTC）" type="datetime-local" step="0.001" value={read.values.known} onChange={e=>read.setValues({known:e.target.value})}/></label></WorkspaceFormSection><p>累计期间不当作独立季度，季度每股盈利不相加为TTM。每股盈利保留原件单位与口径。</p></details>
  <WorkspaceFormActions><button type="button" disabled={!read.ready} onClick={()=>void read.read()}>{read.busy?'正在核对披露财报…':'读取已披露财报'}</button></WorkspaceFormActions>
  {(read.error||read.busy||!result||result.status!=='available')&&<p ref={feedback} tabIndex={-1} role={read.error?'alert':'status'}>{read.error|| (read.busy?'正在核对所选期间与来源…':result?financialReadStatusNames[result.status]:read.validation||'选择口径后读取已归档记录。')}</p>}
  {result?.status==='available'&&result.snapshot&&result.supplement&&read.saved&&<section ref={selected} className="company-financial-supplement reported-financial-result" aria-label="所选时点披露字段"><h4 tabIndex={-1}>本期财务指标</h4><GrossMarginValue value={result.gross_margin}/><OperatingMarginValue value={result.operating_margin}/><FinancialSupplementRecord point={result.supplement} parent={result.snapshot} data={read.saved.data} context fields={['basic_eps','diluted_eps','total_assets','total_liabilities','total_equity','operating_income']}/></section>}
  {read.saved?.history&&<GrossMarginHistory history={read.saved.history}/>}
  {read.saved?.historyError&&<p role="status">{read.saved.historyError}</p>}
  {related?.(read)}
 </section>;
}
