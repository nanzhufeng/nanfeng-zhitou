import type {CurrencyReport} from './CurrencySummaryPanel';
import type {FundHolding} from './FundHoldingsPanel';
import {fundHoldingNavDetails} from './fundSummaryRead';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {formatWorkspaceTime} from './workspaceTime';
import {statusText} from './FundPortfolioScopePanel';

export function FundHoldingNavDetails({holding,report,masked,onSource}:{holding:FundHolding;report:CurrencyReport|null|undefined;masked:boolean;onSource?:(button:HTMLButtonElement)=>void}){
 const value=fundHoldingNavDetails(report,holding);
 const amount=(text:string|undefined)=>masked?'••••':text??'未知';
 const time=(ms:number|undefined)=>ms===undefined?'来源未提供':formatWorkspaceTime(ms);
 return <section className="fund-holding-nav" aria-label="净值与汇率">
  <WorkspaceContentHeading title="净值与汇率" level={3} description={value?'来源声明，外部未核验':'当前持仓的净值来源尚未核实'}/>
  <WorkspaceRecordFields rows={[
   ['净值状态',value?.state==='official'?'已披露净值':value?.state==='estimate'?'估算净值':'来源待核对'],
   [value?.state==='estimate'?'估算净值':'披露净值',`${amount(value?.nav)} ${holding.currency}`],
   ...(value?.state==='official'?([['净值日期',formatWorkspaceTime(value.navDate,true)],['披露时间',formatWorkspaceTime(value.disclosedAt,true)]] as const):[]),
   ...(value?.state==='estimate'?([['估算采集时间',formatWorkspaceTime(value.collectedAt,true)]] as const):[]),
   ['报表币种',value?.reportCurrency??'来源待核对'],
   ['折算汇率',value?.currency===value?.reportCurrency&&value?'同币种，无需折算':value?.rate?`${amount(value.rate)} ${value.reportCurrency} / ${value.currency}`:'来源待核对'],
  ]}/>
  <details className="fund-holding-detail-source"><WorkspaceDisclosureSummary>类型与时效</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[
   ['基金类型','来源未提供'],['QDII 类型与交易日时滞','来源未提供'],['持仓币种',holding.currency],
   ['估值截至',time(value?.at)],['资料截至',time(value?.known)],
  ]}/></details>
  {value?.rateIssue&&<p role="status">汇率：{statusText(value.rateIssue)}</p>}
  {value?.state==='estimate'&&<p>估算净值不作为确认市值或订单确认净值。</p>}
  <WorkspaceFormActions><button type="button" disabled={!onSource} onClick={event=>onSource?.(event.currentTarget)}>查看净值与汇率来源</button></WorkspaceFormActions>
  {!onSource&&<p role="status">尚未取得当前账户与基金的估值来源。</p>}
 </section>;
}
