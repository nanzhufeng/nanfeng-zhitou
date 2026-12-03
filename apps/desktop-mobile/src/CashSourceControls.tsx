import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import './financial-source-sections.css';
import {useState} from 'react';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import type {useCashQuality} from './useCashQuality';
import {cashSeriesKey,cashStatusNames,type CashApplicability,type CashSnapshot} from './cashQualityRead';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
export const cashPeriodNames={annual:'年度',independent_quarter:'独立季度',year_to_date:'年初至今累计'};
export const cashScaleNames={units:'报告币单位',thousands:'千报告币单位',millions:'百万报告币单位',billions:'十亿报告币单位'};
export const cashShareScaleNames={units:'股',thousands:'千股',millions:'百万股',billions:'十亿股'};
export const cashQualityNames={available:'可读',missing:'缺失',stale:'过期',conflict:'冲突',unavailable:'不可用'};
export function CashSourceControls({value:c,data,onReload,period,onPeriod}:{value:ReturnType<typeof useCashQuality>;data:OrdinaryOverviewData;onReload:()=>void;period:string;onPeriod:(value:string)=>void}){
 return <section className="cash-read-controls financial-source-block workspace-form-layout" aria-label="现金质量读取口径">
  {c.outcome&&c.display&&<article className="financial-source-result" aria-label="当前现金质量结果"><div className="financial-source-result-heading"><h3>每股自由现金流</h3><span>{({annual:'年度',quarter:'独立季度',ttm:'TTM'} as const)[c.outcome.window]} · {c.outcome.period_end}</span></div><p className="financial-source-result-value"><strong>{c.display.perShare}</strong><span>{c.display.perShareUnit}</span></p>{c.selected&&<p className="financial-source-provider">{c.selected.provider}</p>}{c.outcome.status!=='ready'&&<p className="financial-source-result-note">{cashStatusNames[c.outcome.status]}</p>}</article>}
  <details className="financial-source-controls" open={!c.selectionLocked}><WorkspaceDisclosureSummary>口径与时点</WorkspaceDisclosureSummary><div className="financial-source-controls-body">
  {!c.selectionLocked&&<WorkspaceSectionTabs className="financial-control-tabs" label="财报读取期间" items={['TTM','年度','季度']} value={period} onChange={onPeriod}/>}
  <WorkspaceFormSection title="读取口径">
   <label>财报口径<select aria-label="现金财报口径" value={c.selected?cashSeriesKey(c.selected):''} disabled={c.busy||c.selectionLocked} onChange={e=>c.setValues({series:e.target.value,end:'',nearZero:''})}><option value="">选择同证券已保存的口径</option>{c.candidates.map((s,i)=><option key={cashSeriesKey(s)} value={cashSeriesKey(s)}>口径 {i+1} · {s.currency} · {s.provider}</option>)}</select></label>
   <label>期间截至<select aria-label="现金质量期间截至" value={c.values.end} disabled={c.busy||!c.selected||c.selectionLocked} onChange={e=>c.setValues({end:e.target.value})}><option value="">选择已保存期间</option>{c.ends.map(end=><option key={end} value={end}>{end}</option>)}</select></label>
   <label>行业适用性<select aria-label="现金质量行业适用性" value={c.values.applicability} disabled={c.busy||!c.selected} onChange={e=>c.setValues({applicability:e.target.value as CashApplicability})}><option value="unknown">尚未确认</option><option value="applicable">已核对，适用标准现金流口径</option><option value="financial">金融与保险，不适用</option><option value="reit">房地产投资信托，需专门口径</option><option value="other_unsupported">其他未适配行业</option></select></label>
   <label>近零阈值（报告币单位）<input aria-label="现金质量近零阈值" inputMode="decimal" value={c.values.nearZero} disabled={c.busy||!c.selected} onChange={e=>c.setValues({nearZero:e.target.value})}/></label>
   <label>来源估计时点（UTC）<WorkspaceDateTimeField aria-label="现金质量估计时点 UTC" type="datetime-local" step="0.001" value={c.values.asof} disabled={c.busy||!c.selected||c.selectionLocked} onChange={e=>c.setValues({asof:e.target.value})}/></label>
   <label>知识截止（UTC）<WorkspaceDateTimeField aria-label="现金质量知识截止 UTC" type="datetime-local" step="0.001" value={c.values.known} disabled={c.busy||!c.selected||c.selectionLocked} onChange={e=>c.setValues({known:e.target.value})}/></label>
  </WorkspaceFormSection>
  {c.selected&&<details><WorkspaceDisclosureSummary>完整财报口径</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["报告币种",c.selected.currency],["会计口径",c.selected.accounting_basis],["股份与拆股口径",c.selected.share_basis],["财年定义",c.selected.fiscal_definition],["净利润与现金流范围",c.selected.income_comparable?'已声明可比':'尚不可比，利润比值不计算']]}/></details>}
  <WorkspaceFormActions><button type="button" className="form-primary" disabled={!c.ready} onClick={()=>void c.read()}>读取现金质量</button>{!data.cash&&<button type="button" disabled={data.loading} onClick={onReload}>重新读取财报来源</button>}</WorkspaceFormActions>
  </div></details>
  {(c.error||c.busy||!c.outcome)&&<p className="earnings-query-feedback" role={c.error?'alert':'status'} aria-live="polite">{c.error|| (c.busy?'正在核对已保存财报…':c.outcome?cashStatusNames[c.outcome.status] :c.validation)}</p>}
  <details className="financial-source-explanation"><WorkspaceDisclosureSummary>计算口径与适用边界</WorkspaceDisclosureSummary><p>标准自由现金流为经营现金流减现金资本支出，分母为同期稀释加权平均股数。TTM仅合计四个连续独立季度，股数按实际天数加权；累计值不重复相加。结果比值保留8位小数，不等于派息或保证可分配现金。缺失、近零或不可比时不补零、不评级。</p></details>
 </section>;
}
export function CashSnapshotSources({data}:{data:OrdinaryOverviewData}){
 const key=JSON.stringify(data.cash?.scope),[page,setPage]=useState({key,count:20}),count=page.key===key?page.count:20;
 const fields=(p:CashSnapshot):[string,string][]=>[["经营现金流",p.operating??'未知'],["现金资本支出",p.cash_capex??'未知'],["同期稀释加权平均股数",p.diluted_shares??'未知'],["股权激励",p.share_compensation??'未知'],["净利润",p.net_income??'未知'],["收入",p.revenue??'未知']];
 const groups=new Map<string,CashSnapshot[]>();
 for(const snapshot of [...(data.cash?.snapshots??[])].sort((a,b)=>b.period.end.localeCompare(a.period.end)||b.observed_ms-a.observed_ms).slice(0,count)){
  const groupKey=JSON.stringify(snapshot.period),group=groups.get(groupKey)??[];group.push(snapshot);groups.set(groupKey,group);
 }
 return <section className="cash-snapshot-sources financial-source-block" aria-label="现金财报来源"><h3>已保存财报</h3>{!data.cash?<p>{data.cashError||'来源待读取。'}</p>:!data.cash.snapshots.length?<p>尚无同证券财报快照。可先核对归档原文，再记录实际期间数据。</p>:[...groups.entries()].map(([groupKey,snapshots])=><details className="financial-source-period" key={groupKey}><WorkspaceDisclosureSummary><strong>{cashPeriodNames[snapshots[0].period.kind]} · {snapshots[0].period.end}</strong><small>{snapshots[0].period.start} 至 {snapshots[0].period.end} · {snapshots.length} 份记录</small></WorkspaceDisclosureSummary><div className="financial-source-versions">{snapshots.map(p=><details key={p.id} className="financial-source-version"><WorkspaceDisclosureSummary><strong>{p.series.provider}</strong><small>{p.series.currency} · {cashQualityNames[p.quality]} · 来源标注 {new Date(p.observed_ms).toISOString()}</small></WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["报告币种与金额单位",`${p.series.currency} · ${cashScaleNames[p.amount_scale]}`],["股数单位",cashShareScaleNames[p.share_scale]],...fields(p)]}/><details><WorkspaceDisclosureSummary>原文口径与来源标识</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["会计口径",p.series.accounting_basis],["股份与拆股口径",p.series.share_basis],["财年定义",p.series.fiscal_definition],["供应商",p.series.provider],["来源标注（UTC）",new Date(p.observed_ms).toISOString()],["来源发布（UTC）",p.published_ms===null?'未提供':new Date(p.published_ms).toISOString()],["本机首次记录（UTC）",new Date(p.recorded_ms).toISOString()],["原件记录",p.source_record],["原件摘要",p.document_sha256],["快照记录",p.id]]}/></details></details>)}</div></details>)}{data.cash&&data.cash.snapshots.length>count&&<WorkspaceFormActions><button type="button" onClick={()=>setPage({key,count:count+20})}>查看更多财报（还有{data.cash.snapshots.length-count}条）</button></WorkspaceFormActions>}</section>;
}
