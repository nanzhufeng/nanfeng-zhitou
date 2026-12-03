import {reportAmountPresentation} from './cashAmountPresentation';
import {useState} from 'react';
import type {CashSnapshot} from './cashQualityRead';
import type {FinancialField,FinancialSupplement} from './companyFinancialSupplement';
import {financialFieldNames,financialFieldLabel} from './companyFinancialSupplement';
import {cashScaleNames,cashPeriodNames} from './CashSourceControls';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import {researchTime} from './researchPresentation';

/** Present one immutable record. Earlier versions never mount an editor. */
export function FinancialSupplementRecord({point,parent,data,context=false,fields}:{point:FinancialSupplement;parent:CashSnapshot;data:OrdinaryOverviewData;context?:boolean;fields?:FinancialField[]}){
 const [originalOpen,setOriginalOpen]=useState(false),d=point.draft;
 const selectedFields=fields??(Object.keys(financialFieldNames) as FinancialField[]).filter(field=>Object.hasOwn(d.values,field));
 const amounts=reportAmountPresentation(Object.fromEntries(selectedFields.filter(field=>field!=='basic_eps'&&field!=='diluted_eps').map(field=>[field,d.values[field]])),parent.amount_scale,parent.series.currency);
 const original=data.research?.facts.find(f=>f.kind==='original'&&f.fact.id===parent.source_record&&f.fact.document_sha256===parent.document_sha256)?.fact;
 return <>
  {context&&<WorkspaceRecordFields rows={[["期间",`${cashPeriodNames[parent.period.kind]} · ${parent.period.start} 至 ${parent.period.end}`]]}/>}
  <WorkspaceRecordFields metrics rows={selectedFields.map(field=>[financialFieldLabel(field,parent.series.currency,d.eps),field==='basic_eps'||field==='diluted_eps'?d.values[field]??'未提供':amounts.values[field]==null?'未提供':<span className="financial-report-amount">{amounts.values[field]} <small>{amounts.unit}</small></span>])}/>
  {d.eps&&<p>每股盈利：{d.eps.accounting==='reported'?'原件披露口径':'公司调整口径'} · {d.eps.unit==='currency_per_share'?'':'百分之一'}{parent.series.currency}/股</p>}
  <details><WorkspaceDisclosureSummary>原始数值与单位</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["报告币与金额单位",`${parent.series.currency} · ${cashScaleNames[parent.amount_scale]}`],...selectedFields.map(field=>[financialFieldLabel(field,parent.series.currency,d.eps),d.values[field]??'未提供'] as const)]}/><p>本机记录：{researchTime(point.recorded_ms)}</p></details>
  {context&&<details onToggle={e=>{if(e.target===e.currentTarget)setOriginalOpen(e.currentTarget.open)}}><WorkspaceDisclosureSummary>本条财报原件</WorkspaceDisclosureSummary>{originalOpen&&(original?<ResearchDocumentBody reading showHeading={false} detailsAfterBody kind="original" fact={original}/>:<p role="status">当前记录的原件尚不能核对。</p>)}</details>}
  {context&&<details><WorkspaceDisclosureSummary>记录与更正关系</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["记录标识",d.id],["上一记录",d.previous_id??'首次补充'],["原财报记录",d.cash_snapshot_id]]}/></details>}
 </>;
}
