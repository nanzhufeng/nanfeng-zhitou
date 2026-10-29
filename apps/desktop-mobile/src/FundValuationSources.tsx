import {statusText,type FundEvaluation} from './FundPortfolioScopePanel';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import './fund-valuation-sources.css';

/** Read existing scoped receipts; no valuation, FX or account inference here. */
export function FundValuationSources({value,currency,masked=false,groupId}:{value:FundEvaluation;currency:string;masked?:boolean;groupId?:string}){
 const rows=groupId?value.rows.filter(row=>row.group.id===groupId):value.rows;
 const amount=(text:string|null|undefined)=>masked?'••••':text??'未知';
 const date=(ms:number|undefined)=>typeof ms==='number'&&Number.isFinite(ms)?new Date(ms).toLocaleDateString('zh-CN'):'日期未知';
 return <section className="fund-valuation-sources" aria-label="基金估值来源"><WorkspaceContentHeading level={3} title={value.scope.label} description={`${groupId?'当前基金 · 范围共 ':''}${value.rows.length} 项基金持仓`}/>
  <div className="fund-source-row-grid">{rows.map(row=><article key={row.group.id}><header><h4>{row.group.label}</h4><span>{row.group.fund_code}</span></header><p className="fund-source-nav-state">{row.nav.state==='official'?'已披露净值':row.nav.state==='estimate'?'估算净值':'净值未知'} · {date(row.nav.nav_date_ms)}</p>
   <WorkspaceRecordFields metrics rows={[[`基金权益估值 · ${row.currency??'币种未知'}`,amount(row.issues.length?null:row.value)],[`换算金额 · ${currency}`,amount(row.issues.length||row.converted?.issue?null:row.converted?.amount)]]}/>
   {row.nav.reason&&<p role="status">{statusText(row.nav.reason)}</p>}{row.issues.map((issue,index)=><p role="status" key={index}>{statusText(issue.code)}</p>)}{row.converted?.issue&&<p role="status">{statusText(row.converted.issue)}</p>}
   <details><WorkspaceDisclosureSummary>份额、净值与来源</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[
    ['确认份额',amount(row.confirmed_shares)],['净值',`${amount(row.nav.nav)} ${row.currency??'币种未知'}`],
    ...(row.pending_distribution?([['独立在途净额',`${amount(row.pending_distribution.amount)} ${row.currency??'币种未知'}`]] as const):[]),
    ['最长净值时效',`${value.nav_max_age_ms/86400000} 天`],
   ]}/><p>来源声明，外部未核验。</p>
   {row.issues.map((issue,index)=><section className="fund-source-issue" key={index}><p>{statusText(issue.code)}</p><WorkspaceRecordFields rows={[
    ['关联订单',issue.order??'未指定'],['已知来源金额',`${amount(issue.known_amount)} ${row.currency??'币种未知'}`],
   ]}/></section>)}
   <details className="fund-source-identifiers"><WorkspaceDisclosureSummary>账户与来源定位</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[
    ['账户标识',row.group.account],['基金目录',row.group.catalog],['基金标识',row.group.fund],['来源定位',row.sources.join('、')||'未提供'],
   ]}/></details></details>
  </article>)}</div>
  {!rows.length&&<p>{groupId?'当前基金来源待核对。':'当前范围未纳入基金，不按零持仓处理。'}</p>}
  <details className="fund-source-scope-receipt"><WorkspaceDisclosureSummary>范围说明与覆盖</WorkspaceDisclosureSummary><p>{value.scope.reason}</p><p>未纳入 {value.excluded_cash.length} 个现金账户、{value.excluded_groups.length} 项基金持仓。</p><WorkspaceRecordFields rows={[['范围标识',value.scope.id]]}/></details>
 </section>;
}
