import './financial-source-sections.css';
import {earningsAccountingLabel,earningsUnitLabel,earningsFiscalLabel as fiscalLabel} from './earningsSourceLabels';
import type {OrdinaryEstimateView} from './ordinaryOverviewRead';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {researchTime} from './researchPresentation';
import {useEffect,useMemo,useState} from 'react';
import {WorkspaceFormActions} from './WorkspaceFormActions';
const qualityNames={available:'可读，仍须核对原件',missing:'缺失',stale:'过期',conflict:'冲突',unavailable:'不可用'};
const sourceTime=(value:number,zone:string)=>new Intl.DateTimeFormat('zh-CN',{timeZone:zone,year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}).format(new Date(value));
/** Original observations only; current values and revisions require their own PIT query. */
export function EarningsSnapshotSources({view,error,loading}:{view:OrdinaryEstimateView|null;error:string;loading:boolean}){
 const [page,setPage]=useState(0);
 useEffect(()=>setPage(0),[view]);
 const ordered=useMemo(()=>[...(view?.snapshots??[])].sort((a,b)=>b.observed_ms-a.observed_ms||b.recorded_ms-a.recorded_ms),[view]);
 const pages=Math.max(1,Math.ceil(ordered.length/20)),currentPage=Math.min(page,pages-1);
 return <section className="earnings-snapshot-sources financial-source-block workspace-form-layout" aria-label="盈利预期原始快照"><h3>盈利预期快照</h3>
  {loading?<p role="status">正在读取盈利预期来源…</p>:!view?<p role="status">{error||'盈利预期来源暂不可读取。'}</p>:view.snapshots.length===0?<p role="status">当前来源没有已归档的一致预期快照。</p>:<>
   <p>以下为原件已保存的观测值，不直接作为当前预期或历史修正。</p>
   {pages>1&&<><p aria-live="polite">第 {currentPage+1} / {pages} 页，共 {ordered.length} 条快照</p><WorkspaceFormActions><button type="button" disabled={currentPage===0} onClick={()=>setPage(currentPage-1)}>上一页快照</button><button type="button" disabled={currentPage===pages-1} onClick={()=>setPage(currentPage+1)}>下一页快照</button></WorkspaceFormActions></>}
   {ordered.slice(currentPage*20,(currentPage+1)*20).map(point=><article key={point.id}><h4>{fiscalLabel(point.series.fiscal_year)} · {point.series.metric==='eps'?'每股盈利':point.series.metric==='revenue'?'收入':'自由现金流'}</h4><WorkspaceRecordFields rows={[["原始观测值",point.value===null?'未知':`${point.value} ${earningsUnitLabel(point.series.unit)}`],["来源状态",qualityNames[point.quality]],["源标注时间（来源时区）",sourceTime(point.observed_ms,point.series.timezone)],["本机取得时间（本机时区）",researchTime(point.recorded_ms)],["供应商",point.series.provider],["会计口径",earningsAccountingLabel(point.series.accounting_basis)]]}/><details><summary>财年口径与原件标识</summary><WorkspaceRecordFields rows={[["原财年标签",point.series.fiscal_year],["原会计口径",point.series.accounting_basis],["财年结束",point.series.fiscal_end],["财年定义",point.series.fiscal_definition],["币种",point.series.currency],["股份口径",point.series.share_basis],["源日期时区",point.series.timezone],["分析师数量",point.analyst_count===null?'未提供':String(point.analyst_count)],["快照标识",point.id],["原件标识",point.source_record],["原件摘要",point.document_sha256]]}/></details></article>)}
  </>}
 </section>;
}
