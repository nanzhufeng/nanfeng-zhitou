import type {CurrencyReport} from './CurrencySummaryPanel';
import {exact} from './mixedFactorsRead';
export type FundProfitBasis={market_value:string;book_cost:string;realized:string;cash_dividends:string;pending_distribution:string;reinvestment_income:string|null};
export type FundProfitPeriod={from_ms:number;to_ms:number};
type Conversion={amount:string|null;rate:string|null;issue:string|null};
export type FundProfitRow={basis?:FundProfitBasis|null;group_id:string;currency:string|null;projection_fingerprint:string|null;nav_date_ms:number|null;held:string|null;cumulative:string|null;converted_held:Conversion|null;converted_cumulative:Conversion|null;issues:string[];latest?:string|null;latest_period?:FundProfitPeriod|null;latest_issue?:string|null;converted_latest?:Conversion|null;latest_basis?:{from_fingerprint:string;to_fingerprint:string;from_cumulative:string;to_cumulative:string}|null};
export type FundProfit={version:string;summary_fingerprint:string;currency:string;at_ms:number;known_ms:number;held:string|null;cumulative:string|null;latest:string|null;latest_issue:string;latest_period?:FundProfitPeriod|null;rows:FundProfitRow[]};
/** A profit response is usable only alongside the exact source valuation it describes. */
export function currentFundProfit(summary:CurrencyReport|null,value:FundProfit|null|undefined):FundProfit|null{
 if(!summary?.fund_portfolio||!value||!['fund-profit-components-v1','fund-profit-components-v2'].includes(value.version)||!/^[0-9a-f]{64}$/.test(value.summary_fingerprint)||value.summary_fingerprint!==summary.fingerprint||value.currency!==summary.query.currency||value.at_ms!==summary.query.at_ms||value.known_ms!==summary.query.known_ms||!Number.isSafeInteger(value.at_ms)||!Number.isSafeInteger(value.known_ms)||value.at_ms<1||value.known_ms<value.at_ms||typeof value.latest_issue!=='string'||!Array.isArray(value.rows)||value.rows.length!==summary.fund_portfolio.rows.length)return null;
 const v2=value.version==='fund-profit-components-v2';
 if(!v2&&(value.latest!==null||value.latest_issue!=='period_comparison_not_read'))return null;
 const groups=summary.fund_portfolio.rows;
 const basisKeys=['market_value','book_cost','realized','cash_dividends','pending_distribution','reinvestment_income'] as const;
 if(value.rows.some(r=>!r||typeof r!=='object'||r.basis!=null&&(typeof r.basis!=='object'||basisKeys.some(key=>typeof r.basis![key]!=='string'&&!(key==='reinvestment_income'&&r.basis![key]===null)))))return null;
 if(new Set(value.rows.map(r=>r.group_id)).size!==value.rows.length||value.rows.some(r=>!groups.some(g=>g.group.id===r.group_id&&g.currency===r.currency)||(!Array.isArray(r.issues)||r.issues.some(v=>typeof v!=='string'))))return null;
 try{
  for(const amount of [value.held,value.cumulative,value.latest,...value.rows.flatMap(r=>[r.held,r.cumulative,r.latest??null,r.converted_latest?.amount??null,r.converted_held?.amount??null,r.converted_cumulative?.amount??null,r.latest_basis?.from_cumulative??null,r.latest_basis?.to_cumulative??null,...(r.basis?Object.values(r.basis):[])])])if(amount!==null){if(typeof amount!=='string')return null;exact(amount)}
  if(v2){
   const validPeriod=(p:FundProfitPeriod|null|undefined)=>p!=null&&Number.isSafeInteger(p.from_ms)&&Number.isSafeInteger(p.to_ms)&&p.from_ms>=0&&p.from_ms<p.to_ms&&p.to_ms<=value.at_ms;
   const samePeriod=(a:FundProfitPeriod|null|undefined,b:FundProfitPeriod|null|undefined)=>a?.from_ms===b?.from_ms&&a?.to_ms===b?.to_ms;
   if(value.latest_period!=null&&(!validPeriod(value.latest_period)||value.rows.some(r=>!samePeriod(r.latest_period,value.latest_period))))return null;
   if(value.latest!==null&&(!validPeriod(value.latest_period)||value.latest_issue!==''||!value.rows.length||value.rows.some(r=>r.latest==null||r.converted_latest?.amount==null)))return null;
   for(const row of value.rows){
    if(row.latest===undefined||row.latest_issue!==null&&typeof row.latest_issue!=='string')return null;
    const source=groups.find(g=>g.group.id===row.group_id)!;
    if(row.latest_period!=null&&(!validPeriod(row.latest_period)||source.nav.state!=='official'||row.latest_period.to_ms!==source.nav.nav_date_ms))return null;
    if(row.latest!==null){
     const b=row.latest_basis;if(!validPeriod(row.latest_period)||row.latest_issue!==null||!b||!(/^[0-9a-f]{64}$/).test(b.from_fingerprint)||!(/^[0-9a-f]{64}$/).test(b.to_fingerprint))return null;
     const a=exact(b.to_cumulative),before=exact(b.from_cumulative),latest=exact(row.latest);
     if((a.n*before.d-before.n*a.d)*latest.d!==latest.n*a.d*before.d)return null;
    }
   }
  }
 }catch{return null;}
 return value;
}
export const fundProfitDate=(period:FundProfitPeriod|null|undefined)=>period?new Date(period.to_ms).toLocaleDateString('zh-CN'):undefined;
export function fundProfitIssue(value:string):string{
 return ({valuation_incomplete:'估值来源仍有缺口',cost_projection_unavailable:'确认成本尚未核实',projection_currency_mismatch:'成本与估值币种不一致',reinvestment_income_not_reconciled:'再投资分红的累计收益来源待核对',profit_fx_unavailable:'收益换算汇率缺失',profit_numeric_limit:'收益金额超出精确计算范围',previous_nav_missing:'上一期已披露净值待核对，最新收益保持未知。',period_sources_incomplete:'期间份额、交易或分红来源不完整，最新收益保持未知。',latest_dates_differ:'各基金比较日期不同，最新收益请查看逐项日期。',period_fx_unavailable:'最新收益换算汇率缺失，原币金额见各基金。',period_comparison_not_read:'尚未核对上一期净值、份额与期间变动，最新收益保持未知。'} as Record<string,string>)[value]??'收益来源尚待核对';
}
