import type {CurrencyReport} from './CurrencySummaryPanel';
import {fundProfitDate,fundProfitIssue,type FundProfit} from './fundProfitRead';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import './fund-profit-sources.css';

export function FundProfitSourcesView({report,profit,masked,onOrders}:{report:CurrencyReport;profit:FundProfit|null;masked:boolean;onOrders:(groupId:string)=>void}){
 const showTotals=Boolean(profit&&(profit.rows.length!==1||profit.rows[0].currency!==profit.currency));
 const amount=(value:string|null|undefined)=>masked?'••••':value??'未知';
 const metric=(value:string|null|undefined,currency:string|null|undefined)=><><strong>{amount(value)}</strong>{currency&&<small>{currency}</small>}</>;
 return <section className="fund-profit-sources" aria-label="基金收益来源">
  <WorkspaceContentHeading title="收益来源"/>
  {!profit?<p role="status">基金收益来源尚未核实，收益保持未知。</p>:<>
   {showTotals&&<WorkspaceRecordFields metrics className="fund-profit-summary" rows={[
    ['最新收益',<>{metric(profit.latest,profit.currency)}<small>{fundProfitDate(profit.latest_period)??'日期待核对'}</small></>],
    ['持有收益',metric(profit.held,profit.currency)],['累计收益',metric(profit.cumulative,profit.currency)],
   ]}/>}
   {profit.latest_issue&&<p>{fundProfitIssue(profit.latest_issue)}</p>}
   {profit.rows.map(row=>{
    const label=report.fund_portfolio?.rows.find(value=>value.group.id===row.group_id)?.group.label??'范围基金';
    return <article className="fund-profit-source-group" key={row.group_id} aria-label={`${label}收益来源`}>
     <WorkspaceContentHeading title={label} description={row.currency??'币种待核对'} level={3}/>
     <WorkspaceRecordFields metrics className="fund-profit-summary" rows={[
      ['最新收益',<>{metric(row.latest,row.currency)}<small>{row.latest_period?`${new Date(row.latest_period.from_ms).toLocaleDateString('zh-CN')} 至 ${fundProfitDate(row.latest_period)}`:'日期待核对'}</small></>],
      ['持有收益',metric(row.held,row.currency)],['累计收益',metric(row.cumulative,row.currency)],
     ]}/>
     {row.latest_issue&&<p>{fundProfitIssue(row.latest_issue)}</p>}
     {row.basis&&<WorkspaceRecordFields className="fund-profit-breakdown" rows={([
      ['净值市值',row.basis.market_value],['剩余账面成本',row.basis.book_cost],['已实现盈亏',row.basis.realized],['现金分红',row.basis.cash_dividends],['待付净分红权益',row.basis.pending_distribution],['再投资分红净收入',row.basis.reinvestment_income],
     ] as const).map(([label,value])=>[label,<>{amount(value)} {row.currency??'币种待核对'}</>] as const)}/>}
     {row.issues.map(issue=><p key={issue}>{fundProfitIssue(issue)}</p>)}
     <WorkspaceFormActions><button type="button" onClick={event=>{event.currentTarget.focus({preventScroll:true});onOrders(row.group_id)}}>查看计算订单</button></WorkspaceFormActions>
     <details className="fund-profit-provenance"><WorkspaceDisclosureSummary>来源记录</WorkspaceDisclosureSummary>
      <WorkspaceRecordFields rows={[
       ['估值时点',new Date(profit.at_ms).toLocaleString('zh-CN')],['净值日期',row.nav_date_ms===null?'待核对':new Date(row.nav_date_ms).toLocaleDateString('zh-CN')],
       ...(row.latest_basis?[
        ['期间累计收益',`${amount(row.latest_basis.from_cumulative)} → ${amount(row.latest_basis.to_cumulative)} ${row.currency??''}`],
        ['期初估值',row.latest_basis.from_fingerprint],['期末估值',row.latest_basis.to_fingerprint],
       ] as const:[]),
       ['估值指纹',profit.summary_fingerprint],['成本投影',row.projection_fingerprint??'未知'],
      ]}/>
     </details>
    </article>;
   })}
  </>}
  <details className="fund-profit-provenance"><WorkspaceDisclosureSummary>收益计算口径</WorkspaceDisclosureSummary><p>持有收益为本次净值市值减去同一截止时点的剩余账面成本；累计收益另计已实现盈亏及已核对分红。原币收益按本次估值汇率折算，未分解历史汇率贡献；含估算净值时，相应收益也为估算。</p></details>
 </section>;
}
