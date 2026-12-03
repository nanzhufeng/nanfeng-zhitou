import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {useNasdaqForecast} from './useNasdaqForecast';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {researchTime} from './researchPresentation';
export function NasdaqForecastPreview({namespace,entry,active,allowed}:{namespace:string;entry:OrdinarySecurity;active:boolean;allowed:boolean}){
 const {report,loading,error}=useNasdaqForecast(namespace,entry,active,allowed);
 if(!report&&!loading&&!error)return null;
 return <section className="financial-source-block workspace-form-layout" aria-label="Nasdaq共识来源预览"><h3>Nasdaq 共识来源预览</h3>
  {loading&&<p role="status">正在读取共识来源…</p>}{error&&<p role="status">{error}{report?' 以下保留上次取得的来源值。':''}</p>}
  {report&&<><p>原来源未说明币种、会计及股份口径；以下仅供核对，尚未保存为预期快照，也未参与修订计算。</p>
   <WorkspaceRecordFields rows={[["本机取得时间",researchTime(report.fetchedMs)],["来源有效时间",report.yearlyAsOf||report.quarterlyAsOf?'见各期间原时间':'未提供'],["币种 / 会计 / 股份口径","未提供"]]}/>
   {(['annual','quarterly'] as const).map(kind=><details key={kind} open><summary>{kind==='annual'?'年度 EPS 共识':'季度 EPS 共识'}</summary>
    <p>来源标注时间：{(kind==='annual'?report.yearlyAsOf:report.quarterlyAsOf)??'未提供'}</p>
    {report.rows.filter(row=>row.kind===kind).map(row=><article key={row.period}><h4>{row.periodMonth}{kind==='annual'?' 财年期末':' 季度期末'}</h4><WorkspaceRecordFields rows={[["共识 EPS",row.consensus??'未知'],["最低 / 最高",`${row.low??'未知'} / ${row.high??'未知'}`],["分析师数量",row.analysts??'未提供']]}/><details><summary>原期间与修订数量</summary><WorkspaceRecordFields rows={[["原期间标签",row.period],["过去四周上调数量",row.up??'未提供'],["过去四周下调数量",row.down??'未提供']]}/><p>修订数量不代表过去 7 / 30 / 90 日的共识值或涨跌幅。</p></details></article>)}
    {!report.rows.some(row=>row.kind===kind)&&<p>此来源没有提供该类期间。</p>}
   </details>)}
   <details><summary>来源地址</summary><p>{report.sourceUrl}</p></details>
  </>}
 </section>;
}
