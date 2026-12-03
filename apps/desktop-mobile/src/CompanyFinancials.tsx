import {reportAmountPresentation} from './cashAmountPresentation';
import {ReportedFinancialMetrics} from './ReportedFinancialMetrics';
import {FinancialSupplementRecord} from './FinancialSupplementRecord';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {FinancialSupplementEditor} from './FinancialSupplementEditor';
import {financialFieldNames,financialTip,type FinancialSupplement} from './companyFinancialSupplement';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {useLayoutEffect,useRef,useState,type MouseEvent} from 'react';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import {useCashQuality} from './useCashQuality';
import {cashStatusNames,type CashMetric,type CashSnapshot} from './cashQualityRead';
import {cashPeriodNames,cashQualityNames,cashScaleNames,cashShareScaleNames} from './CashSourceControls';
import {ResearchReadingCollection} from './ResearchReadingCollection';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {researchTime} from './researchPresentation';
import {securityBackLayers} from './securityBackLayers';
import './company-financials.css';

type SourceAction=(event:MouseEvent<HTMLElement>,selection?:import('./useReportedFinancials').FinancialSourceSelection)=>void;
const periods=['全部','年度','独立季度','累计期间'] as const;
const kinds=['','annual','independent_quarter','year_to_date'] as const;
function ReportDetail({snapshot:p,data,namespace,entry,active,onReload}:{snapshot:CashSnapshot;data:OrdinaryOverviewData;namespace?:string;entry?:OrdinarySecurity;active:boolean;onReload:()=>void}){
 const [open,setOpen]=useState(false);
 const amounts=reportAmountPresentation({revenue:p.revenue,net_income:p.net_income,operating:p.operating,cash_capex:p.cash_capex,share_compensation:p.share_compensation},p.amount_scale,p.series.currency),shares=reportAmountPresentation({diluted:p.diluted_shares},p.share_scale,'股');
 const amount=(key:string)=>amounts.values[key]==null?'未提供':<span className="financial-report-amount">{amounts.values[key]} <small>{amounts.unit}</small></span>;
 const supplement=data.financial?financialTip(data.financial,p.id):null;
 const history=useWorkspaceSourceReading<'history',HTMLDivElement>({active,scope:`${data.key}:${p.id}`,backPriority:securityBackLayers.source+1});
 const [historyCount,setHistoryCount]=useState(20);
 const historyAppend=useRef<{scope:string;index:number;id:string}|null>(null);
 const records=data.financial?.supplements.filter(point=>point.draft.cash_snapshot_id===p.id)??[],byId=new Map(records.map(p=>[p.draft.id,p])),ordered:FinancialSupplement[]=[];
 for(let point=supplement;point&&ordered.length<10000;point=point.draft.previous_id?byId.get(point.draft.previous_id)??null:null)ordered.push(point);
 useLayoutEffect(()=>{const pending=historyAppend.current;historyAppend.current=null;if(!pending||!active||!history.reading||pending.scope!==`${data.key}:${p.id}`||ordered[pending.index]?.draft.id!==pending.id)return;history.reader.current?.querySelectorAll<HTMLButtonElement>('.research-reading-record')[pending.index]?.focus({preventScroll:true});},[historyCount,active,history.reading,data.key,p.id]);
 const original=data.research?.facts.find(f=>f.kind==='original'&&f.fact.id===p.source_record&&f.fact.document_sha256===p.document_sha256)?.fact;
 return <div ref={history.root}><div hidden={Boolean(history.reading)}>
  <WorkspaceRecordFields rows={[["期间",`${p.period.start} 至 ${p.period.end}`],["财年",p.period.fiscal_year]]}/>
  <WorkspaceRecordFields metrics rows={[["营业收入",amount('revenue')],["净利润",amount('net_income')],["经营现金流",amount('operating')],["现金资本支出",amount('cash_capex')],["股权激励",amount('share_compensation')],["同期稀释加权平均股数",shares.values.diluted==null?'未提供':<span className="financial-report-amount">{shares.values.diluted} <small>{shares.unit}</small></span>]]}/>
  <details><WorkspaceDisclosureSummary>原始数值与单位</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["报告币与金额单位",`${p.series.currency} · ${cashScaleNames[p.amount_scale]}`],["股数单位",cashShareScaleNames[p.share_scale]],["营业收入",p.revenue??'未提供'],["净利润",p.net_income??'未提供'],["经营现金流",p.operating??'未提供'],["现金资本支出",p.cash_capex??'未提供'],["股权激励",p.share_compensation??'未提供'],["同期稀释加权平均股数",p.diluted_shares??'未提供']]}/></details>
  {supplement&&<section className="company-financial-supplement" aria-label="同原件补充财报"><h4>补充报表字段</h4><FinancialSupplementRecord point={supplement} parent={p} data={data}/>{records.length>1&&<WorkspaceFormActions><button type="button" onClick={event=>history.open('history',event.currentTarget)}>查看补充更正历史（{records.length}条）</button></WorkspaceFormActions>}</section>}
  {!data.financial&&<p role="status">{data.financialError||'补充财报来源尚未核对。'}</p>}
  {namespace&&entry&&data.financial&&data.financialCaptureAllowed&&<FinancialSupplementEditor key={`${data.key}:${p.id}`} parent={p} data={data} namespace={namespace} entry={entry} active={active&&!history.reading} onSaved={onReload}/>}
  <details className="company-financial-original" onToggle={event=>{if(event.target===event.currentTarget)setOpen(event.currentTarget.open)}}><WorkspaceDisclosureSummary>财报原件</WorkspaceDisclosureSummary>{open&&(original?<ResearchDocumentBody reading showHeading={false} detailsAfterBody kind="original" fact={original}/>:<p role="status">原件与当前财报记录无法核对，未替换为其他资料。</p>)}</details>
  <details><WorkspaceDisclosureSummary>口径与来源</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["会计口径",p.series.accounting_basis],["股份口径",p.series.share_basis],["财年定义",p.series.fiscal_definition],["来源",p.series.provider],["资料状态",cashQualityNames[p.quality]],["来源观测",researchTime(p.observed_ms)],["来源发布",p.published_ms===null?'未提供':researchTime(p.published_ms)],["本机记录",researchTime(p.recorded_ms)],["原件校验值",p.document_sha256]]}/></details>
 </div>{history.reading&&<section ref={history.reader} className="financial-supplement-history" aria-label="财报补充历史"><WorkspaceSectionHeading title="财报补充历史" onBack={history.close} backLabel="返回本次财报"/>
  <ResearchReadingCollection label="补充更正" scope={`${data.key}:${p.id}`} active={active} backPriority={securityBackLayers.source+2} records={ordered.slice(0,historyCount).map((point,i)=>({id:point.draft.id,title:`第${ordered.length-i}次记录 · ${researchTime(point.recorded_ms)}`,description:point.draft.previous_id?'追加更正':'首次补充'}))} listFooter={ordered.length>historyCount&&<WorkspaceFormActions><button type="button" onClick={()=>{const next=ordered[historyCount];if(next)historyAppend.current={scope:`${data.key}:${p.id}`,index:historyCount,id:next.draft.id};setHistoryCount(n=>n+20)}}>查看更多更正记录</button></WorkspaceFormActions>}>{id=>{const point=byId.get(id);return point?<FinancialSupplementRecord point={point} parent={p} data={data} context/>:null}}</ResearchReadingCollection>
 </section>}</div>;
}
/** Existing source snapshots only: no period summation, conversion or inferred balance sheet. */
export function CompanyFinancialReports({data,active,onSources,onReload,namespace,entry}:{data:OrdinaryOverviewData;active:boolean;onSources:SourceAction;onReload:()=>void;namespace?:string;entry?:OrdinarySecurity}){
 const [filter,setFilter]=useState<string>('全部');
 const retryScope=useRef(''),sourceButton=useRef<HTMLButtonElement>(null);
 useLayoutEffect(()=>{if(!active||retryScope.current&&retryScope.current!==data.key){retryScope.current='';return;}if(data.cash&&retryScope.current===data.key){retryScope.current='';sourceButton.current?.focus({preventScroll:true});}},[active,data.key,data.cash]);
 const [paging,setPaging]=useState({key:'',count:20}),pagingKey=`${data.key}:${filter}`,count=paging.key===pagingKey?paging.count:20;
 const view=data.cash,kind=kinds[periods.indexOf(filter as typeof periods[number])];
 const rows=[...(view?.snapshots??[])].filter(p=>!kind||p.period.kind===kind).sort((a,b)=>b.period.end.localeCompare(a.period.end)||b.observed_ms-a.observed_ms||a.id.localeCompare(b.id));
 return <section className="company-financials workspace-form-layout" aria-label="公司财务报表">
  <WorkspaceSectionTabs label="财报期间类别" items={periods} value={filter} onChange={setFilter} secondary/>
  {data.loading&&<p role="status">正在核对财报来源…</p>}
  {!view?<p role="alert">{data.cashError||'财报来源尚未读到，当前记录未知。'}</p>:<ResearchReadingCollection label="财报" scope={`${data.key}:${filter}`} active={active} backPriority={securityBackLayers.source} listFooter={rows.length>count&&<WorkspaceFormActions><button type="button" onClick={()=>setPaging({key:pagingKey,count:count+20})}>查看更多财报（还有{rows.length-count}条）</button></WorkspaceFormActions>} emptyMessage={view.snapshots.length?'没有这一期间类别的财报记录。':'当前证券没有已归档的结构化财报摘录。'} records={rows.slice(0,count).map(p=>({id:p.id,title:`${cashPeriodNames[p.period.kind]} · ${p.period.start} 至 ${p.period.end}`,description:`${p.series.currency} · ${p.series.provider} · ${cashQualityNames[p.quality]} · ${researchTime(p.observed_ms)}`}))}>{id=>{const snapshot=rows.find(p=>p.id===id);return snapshot?<ReportDetail key={id} snapshot={snapshot} data={data} namespace={namespace} entry={entry} active={active} onReload={onReload}/>:null}}</ResearchReadingCollection>}
  <WorkspaceFormActions>{!view&&!data.loading&&<button type="button" onClick={()=>{retryScope.current=data.key;onReload()}}>重新读取财报来源</button>}<button ref={sourceButton} type="button" onClick={onSources}>查看财报来源与记录</button></WorkspaceFormActions>
 </section>;
}
function metric(value:CashMetric|undefined,unit=''){
 if(!value)return '未读取';
 if(value.state==='available')return `${value.value}${unit}`;
 return ({missing:'来源缺失',non_positive_denominator:'分母非正，未计算',near_zero_denominator:'分母近零，未计算',not_comparable:'口径不可比'} as const)[value.state];
}
/** Present the original checked deterministic response; never calculate financial ratios here. */
export function CompanyFinancialMetrics({cash,onSources,data,namespace,entry,active=true}:{cash:ReturnType<typeof useCashQuality>;onSources:SourceAction;data?:OrdinaryOverviewData;namespace?:string;entry?:OrdinarySecurity;active?:boolean}){
 if(data&&namespace&&entry)return <section className="company-financials workspace-form-layout" aria-label="公司财务指标"><ReportedFinancialMetrics data={data} namespace={namespace} entry={entry} active={active} related={read=><CashMetricsBody cash={read.alignedCash} onSources={event=>onSources(event,read.sourceSelection)} heading/>}/></section>;
 return <CashMetricsBody cash={cash} onSources={onSources}/>;
}
function CashMetricsBody({cash,onSources,heading=false}:{cash:Pick<ReturnType<typeof useCashQuality>,'outcome'|'selected'|'busy'|'error'|'validation'>;onSources:SourceAction;heading?:boolean}){
 const outcome=cash.outcome,v=outcome?.values;
 return <section className="company-financials workspace-form-layout" aria-label="现金流与转化指标">
  {heading&&<h3 className="company-cash-metrics-heading">现金流与转化指标</h3>}
  <WorkspaceRecordFields rows={[["读取期间",outcome?`${({annual:'年度',quarter:'独立季度',ttm:'TTM'} as const)[outcome.window]} · ${outcome.period_end}`:'待核对'],["报告币种",outcome?.series.currency??cash.selected?.currency??'未提供']]}/>
  <WorkspaceRecordFields className="company-financial-metrics" rows={[["自由现金流／股",metric(v?.per_share,outcome?` ${outcome.series.currency}/股`:'')],["经营现金流／净利润",metric(v?.cfo_to_income)],["自由现金流／净利润",metric(v?.fcf_to_income)],["股权激励／自由现金流",metric(v?.sbc_to_fcf_percent,'%')],["资本开支／营业收入",metric(v?.capex_to_revenue_percent,'%')]]}/>
  {(cash.error||cash.busy||!outcome||outcome.status!=='ready')&&<p role={cash.error?'alert':'status'}>{cash.error|| (cash.busy?'正在核对所选财报…':outcome?cashStatusNames[outcome.status]:cash.validation)}</p>}
  <WorkspaceFormActions><button type="button" onClick={onSources}>核对指标口径与来源</button></WorkspaceFormActions>
  <details><WorkspaceDisclosureSummary>指标口径</WorkspaceDisclosureSummary><p>以上沿同一财报口径、实际期间和两个读取时点计算。TTM仅使用四个连续独立季度；缺失、来源冲突、近零或不可比时不补零。</p><p>资产负债及实际每股盈利可在财务报表中核对；此处不推算尚缺口径的比率。</p></details>
 </section>;
}
