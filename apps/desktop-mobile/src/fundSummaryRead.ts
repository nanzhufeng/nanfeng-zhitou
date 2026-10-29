import type {CurrencyReport} from './CurrencySummaryPanel';
import {add,exact,exactText} from './mixedFactorsRead';
import {currentFundProfit,fundProfitDate,type FundProfit} from './fundProfitRead';
import type {FundHolding} from './FundHoldingsPanel';

/** Display the existing valuation row only; never derive profit from a NAV. */
export function fundHoldingValue(report:CurrencyReport|null|undefined,holding:FundHolding):{confirmed?:string;estimated?:string;at?:number;navDate?:number;observedAt?:number;estimatedNav?:string;scope?:string}{
 if(!report?.fund_portfolio||!report.query.fund_scope||report.fund_portfolio.scope.id!==report.query.fund_scope.id||report.fund_portfolio.scope.owner!==holding.owner||!Array.isArray(report.fund_portfolio.rows)||!Array.isArray(report.fund_portfolio.scope.groups))return {};
 const rows=report.fund_portfolio.rows.filter(r=>r.group.account===holding.account&&r.group.catalog===holding.catalog&&r.group.fund===holding.fund);
 if(rows.length!==1)return {};
 const row=rows[0],projection=holding.projection.state==='ready'?holding.projection.projection:undefined;
 if(!projection||row.currency!==holding.currency||row.confirmed_shares===null||!['official','estimate'].includes(row.nav.state))return {};
 const group=report.fund_portfolio.scope.groups.filter(g=>g.id===row.group.id&&g.account===holding.account&&g.catalog===holding.catalog&&g.fund===holding.fund);
 if(group.length!==1)return {};
 try{
  const left=exact(row.confirmed_shares),right=exact(projection.confirmed_shares);
  if(left.n*right.d!==right.n*left.d||row.pending_distribution&&exact(row.pending_distribution.amount).n!==0n)return {};
  if(row.nav.state==='estimate'){
   const collected=row.nav.collected_ms;
   if(row.value!==null||row.issues.some(issue=>issue.code!=='estimated_nav_not_complete')||!Number.isSafeInteger(collected)||collected!<0||!Number.isSafeInteger(report.query.known_ms)||collected!>report.query.known_ms)return {};
   const nav=row.nav.nav===undefined?null:exact(row.nav.nav);if(!nav||nav.n<=0n)return {};
   return {at:report.query.at_ms,observedAt:collected,estimatedNav:exactText(nav),scope:report.fund_portfolio.scope.label};
  }
  if(row.issues.length||row.value===null||!Number.isSafeInteger(row.nav.nav_date_ms)||row.nav.nav_date_ms!<0||row.nav.nav_date_ms!>report.query.at_ms)return {};
  const amount=exact(row.value);if(amount.n<0n)return {};
  const value=exactText(amount);
  return {confirmed:row.nav.state==='official'?value:undefined,estimated:value,at:report.query.at_ms,navDate:row.nav.nav_date_ms,scope:report.fund_portfolio.scope.label};
 }catch{return {};}
}

/** Never combine a newer cost projection with an older valuation's profit. */
export function fundHoldingProfit(report:CurrencyReport|null|undefined,holding:FundHolding,performance:FundProfit|null|undefined):{held?:string;cumulative?:string;latest?:string;latestDate?:string}{
 const value=fundHoldingValue(report,holding),profit=currentFundProfit(report??null,performance);
 if(!profit||!report?.fund_portfolio||report.fund_portfolio.scope.owner!==holding.owner||report.query.fund_scope?.id!==report.fund_portfolio.scope.id)return {};
 const sources=report.fund_portfolio.rows.filter(row=>row.group.account===holding.account&&row.group.catalog===holding.catalog&&row.group.fund===holding.fund&&row.currency===holding.currency);
 if(sources.length!==1)return {};
 const row=profit.rows.find(row=>row.group_id===sources[0].group.id);
 const latest=profit.version==='fund-profit-components-v2'&&row?.latest_period?{latest:row.latest??undefined,latestDate:fundProfitDate(row.latest_period)}:{};
 if(value.estimated===undefined||holding.pending_orders||holding.projection.state!=='ready'||!holding.projection.projection)return latest;
 const p=holding.projection.projection;
 if(!row?.basis||p.cash_dividend_entitlement===undefined)return latest;
 const equal=(left:string,right:string)=>{const a=exact(left),b=exact(right);return a.n*b.d===b.n*a.d};
 try{
  if(!equal(row.basis.market_value,value.estimated)||!equal(row.basis.book_cost,p.book_cost)||!equal(row.basis.realized,p.realized_pnl)||!equal(row.basis.cash_dividends,p.cash_dividend_entitlement))return latest;
  return {...latest,held:row.held??undefined,cumulative:row.cumulative??undefined};
 }catch{return latest;}
}
export function fundSummaryValue(report:CurrencyReport|null,scope:string,currency:string):{confirmed:string|null;estimated:string|null;reason:string}{
 const unavailable=(reason:string)=>({confirmed:null,estimated:null,reason});
 if(!report||!scope||report.query.fund_scope?.id!==scope||report.query.currency!==currency||report.fund_portfolio?.scope.id!==scope)return unavailable('尚未取得当前统计范围的估值。');
 const rows=report.fund_portfolio.rows;
 if(!rows.length)return unavailable('当前范围未纳入基金持仓，不能按零处理。');
 try{
  if(rows.some(r=>r.issues.length||r.value===null||!r.converted||r.converted.amount===null||r.converted.issue||r.pending_distribution&&exact(r.pending_distribution.amount).n!==0n))return unavailable('部分持仓、净值、在途或汇率来源待核对，完整市值保持未知。');
  const total=exactText(rows.reduce((sum,row)=>add(sum,exact(row.converted!.amount)),exact('0')));
  const official=rows.every(row=>row.nav.state==='official');
  if(!rows.every(row=>['official','estimate'].includes(row.nav.state)))return unavailable('净值状态尚未核实。');
  return {confirmed:official?total:null,estimated:total,reason:official?'按已披露净值计算；来源声明，外部未核验。':'含估算净值，不能当作确认市值。'};
 }catch{return unavailable('金额无法精确汇总，请核对原始来源。');}
}


/** Identity binding only; source amounts remain owned by the original summary and ledger. */
export function fundHoldingSourceReport(report:CurrencyReport|null|undefined,holding:FundHolding):{summary:CurrencyReport;groupId:string}|null {
 const portfolio=report?.fund_portfolio;
 if(!report||!portfolio||!Array.isArray(portfolio.rows)||!Array.isArray(portfolio.scope.groups)||portfolio.scope.owner!==holding.owner||report.query.fund_scope?.id!==portfolio.scope.id||!/^[0-9a-f]{64}$/.test(report.fingerprint)||!Number.isSafeInteger(report.query.at_ms)||report.query.at_ms<0||!Number.isSafeInteger(report.query.known_ms)||report.query.known_ms<0)return null;
 const matches=(g:{account:string;catalog:string;fund:string})=>g.account===holding.account&&g.catalog===holding.catalog&&g.fund===holding.fund;
 const rows=portfolio.rows.filter(row=>matches(row.group)&&row.currency===holding.currency);
 if(rows.length!==1||portfolio.rows.filter(row=>matches(row.group)).length!==1||portfolio.scope.groups.filter(g=>g.id===rows[0].group.id&&matches(g)).length!==1)return null;
 return {summary:report,groupId:rows[0].group.id};
}

/** Read the bound NAV observation as recorded; this never prices a holding. */
export function fundHoldingNavDetails(report:CurrencyReport|null|undefined,holding:FundHolding){
 const source=fundHoldingSourceReport(report,holding);if(!source)return null;
 const summary=source.summary,row=summary.fund_portfolio!.rows.find(value=>value.group.id===source.groupId)!;
 const time=(value:unknown):value is number=>typeof value==='number'&&Number.isSafeInteger(value)&&value>=0&&value<=253402300799999;
 const positive=(value:unknown):value is string=>typeof value==='string'&&/^\d+(?:\.\d+)?$/.test(value)&&exact(value).n>0n;
 const nav=row.nav,id=nav.observation_id;
 if(!time(summary.query.at_ms)||!time(summary.query.known_ms)||summary.query.known_ms<summary.query.at_ms||!row.currency||!(/^[A-Z]{3}$/).test(row.currency)||!(/^[A-Z]{3}$/).test(summary.query.currency)||!id||!(/^[0-9a-f]{32}$/).test(id)||!Array.isArray(row.sources)||row.sources.filter(value=>value===id).length!==1||!positive(nav.nav))return null;
 const dates=nav.state==='official'&&time(nav.nav_date_ms)&&time(nav.disclosure_date_ms)&&nav.nav_date_ms<=nav.disclosure_date_ms&&nav.disclosure_date_ms<=summary.query.at_ms?{navDate:nav.nav_date_ms,disclosedAt:nav.disclosure_date_ms}:nav.state==='estimate'&&time(nav.collected_ms)&&nav.collected_ms<=summary.query.at_ms?{collectedAt:nav.collected_ms}:null;
 if(!dates)return null;
 return {state:nav.state,nav:nav.nav,...dates,at:summary.query.at_ms,known:summary.query.known_ms,currency:row.currency,reportCurrency:summary.query.currency,sourceId:id,rate:!row.converted?.issue&&positive(row.converted?.rate)?row.converted.rate:undefined,rateIssue:row.converted?.issue??undefined,issues:row.issues};
}
