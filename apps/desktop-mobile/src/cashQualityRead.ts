import {canonicalEarningsDecimal} from './earningsRevisionRead';
export type CashScope={owner:string;catalog:string;entity:string};
export type CashSeries={scope:CashScope;currency:string;accounting_basis:string;share_basis:string;fiscal_definition:string;provider:string;income_comparable:boolean};
export type CashScale='units'|'thousands'|'millions'|'billions';
export type CashPeriod={start:string;end:string;fiscal_year:string;kind:'annual'|'independent_quarter'|'year_to_date'};
export type CashSnapshot={id:string;series:CashSeries;period:CashPeriod;amount_scale:CashScale;share_scale:CashScale;operating:string|null;cash_capex:string|null;diluted_shares:string|null;share_compensation:string|null;net_income:string|null;revenue:string|null;source_record:string;document_sha256:string;observed_ms:number;recorded_ms:number;published_ms:number|null;quality:'available'|'missing'|'stale'|'conflict'|'unavailable'};
export type CashView={scope:CashScope;checked_ms:number;snapshots:CashSnapshot[]};
export type CashApplicability='applicable'|'unknown'|'financial'|'reit'|'other_unsupported';
export type CashQuery={series:CashSeries;window:'annual'|'quarter'|'ttm';period_end:string;as_of_ms:number;known_ms:number;near_zero:string;applicability:CashApplicability};
export type CashMetric={value:string|null;state:'available'|'missing'|'non_positive_denominator'|'near_zero_denominator'|'not_comparable'};
export type CashValues={operating:string|null;cash_capex:string|null;free_cash:string|null;diluted_shares:string|null;share_compensation:string|null;net_income:string|null;revenue:string|null;per_share:CashMetric;sbc_to_fcf_percent:CashMetric;cfo_to_income:CashMetric;fcf_to_income:CashMetric;capex_to_revenue_percent:CashMetric};
export type CashOutcome={algorithm:'cash-quality-v1';series:CashSeries;window:CashQuery['window'];status:'ready'|'partial'|'missing'|'insufficient_history'|'stale'|'source_conflict'|'not_applicable'|'applicability_unknown';period_start:string|null;period_end:string;days:number;inputs:CashSnapshot[];values:CashValues|null};
export const cashAmountFields=['operating','cash_capex','diluted_shares','share_compensation','net_income','revenue'] as const;
const object=(v:unknown):v is Record<string,any>=>!!v&&typeof v==='object'&&!Array.isArray(v);
export const cashTime=(v:unknown):v is number=>typeof v==='number'&&Number.isSafeInteger(v)&&v>=0&&v<=253402300799999;
export const cashDate=(v:unknown):v is string=>typeof v==='string'&&v>='1970-01-01'&&/^\d{4}-\d{2}-\d{2}$/.test(v)&&Number.isFinite(Date.parse(v+'T00:00:00Z'))&&new Date(v+'T00:00:00Z').toISOString().slice(0,10)===v;
export function cashDecimal(v:unknown):v is string{
 if(typeof v!=='string'||v.length>96||! /^-?\d+(\.\d+)?$/.test(v))return false;
 const c=canonicalEarningsDecimal(v),[whole,fraction='']=c.replace('-','').split('.');return fraction.length<=28&&BigInt(whole+fraction)<=79228162514264337593543950335n;
}
export const cashSeriesKey=(s:CashSeries)=>JSON.stringify([s.scope.owner,s.scope.catalog,s.scope.entity,s.currency,s.accounting_basis,s.share_basis,s.fiscal_definition,s.provider,s.income_comparable]);
export const sameCashScope=(a:{owner?:unknown;catalog?:unknown;entity?:unknown},b:CashScope)=>a.owner===b.owner&&a.catalog===b.catalog&&a.entity===b.entity;
const id=(v:unknown,n=32)=>typeof v==='string'&&new RegExp(`^[a-f0-9]{${n}}$`,'i').test(v);
const text=(v:unknown,n:number)=>typeof v==='string'&&!!v.trim()&&new TextEncoder().encode(v).length<=n&&!/[\x00-\x1f\x7f]/.test(v);
export function checkedCashSnapshot(v:unknown,scope:CashScope,checked:number,originals:readonly any[]):CashSnapshot|null{
 if(!object(v)||!id(v.id)||!object(v.series)||!object(v.series.scope)||!sameCashScope(v.series.scope,scope)||!object(v.period))return null;
 const s=v.series,p=v.period;
 if(!['accounting_basis','share_basis','fiscal_definition'].every(k=>text(s[k],256))||!text(s.provider,128)||typeof s.income_comparable!=='boolean'||! /^[A-Z]{3}$/.test(s.currency)||!cashDate(p.start)||!cashDate(p.end)||!text(p.fiscal_year,64))return null;
 const days=(Date.parse(p.end)-Date.parse(p.start))/86400000+1;
 if(!['annual','independent_quarter','year_to_date'].includes(p.kind)||!Number.isInteger(days)||!({annual:days>=350&&days<=380,independent_quarter:days>=70&&days<=110,year_to_date:days>=1&&days<=380} as Record<string,boolean>)[p.kind])return null;
 if(!['units','thousands','millions','billions'].includes(v.amount_scale)||!['units','thousands','millions','billions'].includes(v.share_scale)||!cashAmountFields.every(k=>v[k]===null||cashDecimal(v[k])))return null;
 if(v.cash_capex?.startsWith('-')&&canonicalEarningsDecimal(v.cash_capex)!=='0'||v.diluted_shares!==null&&(v.diluted_shares.startsWith('-')||canonicalEarningsDecimal(v.diluted_shares)==='0'))return null;
 if(!id(v.source_record)||!id(v.document_sha256,64)||!cashTime(v.observed_ms)||!cashTime(v.recorded_ms)||v.observed_ms>v.recorded_ms||v.recorded_ms>checked||Date.parse(p.end)>v.observed_ms||v.published_ms!==null&&(!cashTime(v.published_ms)||v.published_ms>v.observed_ms)||!['available','missing','stale','conflict','unavailable'].includes(v.quality))return null;
 if(!originals.some(o=>o.id===v.source_record&&object(o.scope)&&sameCashScope(o.scope,scope)&&o.document_sha256===v.document_sha256&&o.collected_ms<=v.recorded_ms))return null;
 return v as CashSnapshot;
}
export function checkedCashView(v:unknown,scope:CashScope,originals:readonly any[]):CashView|null{
 if(!object(v)||!object(v.scope)||!id(scope.owner)||!id(scope.catalog)||!id(scope.entity)||!sameCashScope(v.scope,scope)||!cashTime(v.checked_ms)||!Array.isArray(v.snapshots)||v.snapshots.length>10000)return null;
 const ids=new Set<string>();for(const p of v.snapshots){if(!checkedCashSnapshot(p,scope,v.checked_ms,originals)||ids.has(p.id))return null;ids.add(p.id);}return v as CashView;
}
const ordered=(v:unknown):unknown=>Array.isArray(v)?v.map(ordered):object(v)?Object.fromEntries(Object.entries(v).sort(([a],[b])=>a<b?-1:a>b?1:0).map(([k,v])=>[k,ordered(v)])):v;
export const cashCanonical=(v:unknown)=>JSON.stringify(ordered(v));
export const cashQueryKey=(q:CashQuery)=>cashCanonical({...q,near_zero:canonicalEarningsDecimal(q.near_zero)});
export function makeCashQuery(view:CashView,series:CashSeries,window:CashQuery['window'],end:string,asof:number,known:number,nearZero:string,applicability:CashApplicability):CashQuery{
 if(!sameCashScope(series.scope,view.scope)||!view.snapshots.some(p=>cashSeriesKey(p.series)===cashSeriesKey(series)))throw Error('请选择当前证券的财报口径。');
 if(!cashDate(end)||!cashTime(asof)||!cashTime(known)||asof>view.checked_ms||known>view.checked_ms||Date.parse(end)>asof)throw Error('请核对期间及两个读取时点，不能晚于本次来源读取时间。');
 if(!cashDecimal(nearZero)||canonicalEarningsDecimal(nearZero).startsWith('-')||canonicalEarningsDecimal(nearZero)==='0')throw Error('近零阈值须为报告币单位的正数。');
 if(!['annual','quarter','ttm'].includes(window)||!['applicable','unknown','financial','reit','other_unsupported'].includes(applicability))throw Error('请核对期间和行业适用性。');
 return {series,window,period_end:end,as_of_ms:asof,known_ms:known,near_zero:canonicalEarningsDecimal(nearZero),applicability};
}
export function checkedCashOutcome(result:unknown,query:CashQuery,view:CashView):CashOutcome{
 const fail=()=>{throw Error('现金质量回执与所选口径或来源不一致。')};
 if(!sameCashScope(query.series.scope,view.scope)||query.as_of_ms>view.checked_ms||query.known_ms>view.checked_ms)return fail();
 if(!object(result)||!object(result.cash_quality))return fail();const {query:echo,outcome:o}=result.cash_quality;
 if(!object(echo)||cashQueryKey(echo as CashQuery)!==cashQueryKey(query)||!object(o)||o.algorithm!=='cash-quality-v1'||!object(o.series)||cashSeriesKey(o.series as CashSeries)!==cashSeriesKey(query.series)||o.window!==query.window||o.period_end!==query.period_end||!['ready','partial','missing','insufficient_history','stale','source_conflict','not_applicable','applicability_unknown'].includes(o.status)||!Number.isInteger(o.days)||o.days<0||o.days>65535||o.period_start!==null&&!cashDate(o.period_start)||!Array.isArray(o.inputs)||o.inputs.length>4)return fail();
 const ids=new Set<string>();for(const p of o.inputs){if(!object(p)||ids.has(p.id)||!view.snapshots.some(source=>source.id===p.id&&cashCanonical(source)===cashCanonical(p))||cashSeriesKey(p.series)!==cashSeriesKey(query.series)||p.observed_ms>query.as_of_ms||p.recorded_ms>query.known_ms)return fail();ids.add(p.id);}
 if(!['ready','partial'].includes(o.status)){if(o.values!==null)return fail();return o as CashOutcome;}
 if(!object(o.values)||o.inputs.length!==(query.window==='ttm'?4:1)||o.inputs.at(-1)?.period.end!==query.period_end||o.period_start!==o.inputs[0]?.period.start||o.days<1||o.days>380||o.inputs.some((p:CashSnapshot)=>p.quality!=='available'||p.period.kind!==(query.window==='annual'?'annual':'independent_quarter')))return fail();
 const v=o.values;if(!['operating','cash_capex','free_cash','diluted_shares','share_compensation','net_income','revenue'].every(k=>v[k]===null||cashDecimal(v[k])))return fail();
 for(const key of ['per_share','sbc_to_fcf_percent','cfo_to_income','fcf_to_income','capex_to_revenue_percent']){const m=v[key];if(!object(m)||!['available','missing','non_positive_denominator','near_zero_denominator','not_comparable'].includes(m.state)||(m.state==='available'?!cashDecimal(m.value):m.value!==null))return fail();}
 return o as CashOutcome;
}
export const cashStatusNames:Record<CashOutcome['status'],string>={ready:'已读取所选期间',partial:'部分字段或利润口径待核对',missing:'所选期间来源不足',insufficient_history:'连续四个独立季度资料不足',stale:'来源过期',source_conflict:'来源冲突',not_applicable:'行业口径不适用',applicability_unknown:'行业适用性待确认'};
export const cashMetricText=(m:CashMetric|undefined)=>!m?undefined:m.state==='available'?m.value??undefined:({missing:'—',non_positive_denominator:'不适用',near_zero_denominator:'近零，未计算',not_comparable:'口径不可比'} as const)[m.state];
export type CashHistory={algorithm:'cash-quality-v1';from:string;three_year_from:string;to:string;points:{gap_before:boolean;outcome:CashOutcome}[]};
const yearsBefore=(end:string,years:number)=>{const year=Number(end.slice(0,4))-years;if(year<1970)return '1970-01-01';const candidate=String(year)+end.slice(4);return cashDate(candidate)?candidate:`${year}-02-28`};
export function checkedCashHistory(result:unknown,query:CashQuery,view:CashView):CashHistory{
 const fail=()=>{throw Error('历史财报回执与所选期间或来源不一致。')};
 if(!object(result)||!object(result.cash_history))return fail();const {query:echo,history:h}=result.cash_history;
 if(!object(echo)||cashQueryKey(echo as CashQuery)!==cashQueryKey(query)||!object(h)||h.algorithm!=='cash-quality-v1'||h.to!==query.period_end||h.from!==yearsBefore(query.period_end,5)||h.three_year_from!==yearsBefore(query.period_end,3)||!Array.isArray(h.points)||h.points.length<1||h.points.length>64)return fail();
 const expected=[...new Set([...view.snapshots.filter(p=>cashSeriesKey(p.series)===cashSeriesKey(query.series)&&p.period.kind===(query.window==='annual'?'annual':'independent_quarter')&&p.period.end>h.from&&p.period.end<=query.period_end&&p.observed_ms<=query.as_of_ms&&p.recorded_ms<=query.known_ms).map(p=>p.period.end),query.period_end])].sort();
 if(expected.length!==h.points.length)return fail();
 let previous:CashOutcome|undefined;
 for(let i=0;i<h.points.length;i++){
  const p=h.points[i];if(!object(p)||typeof p.gap_before!=='boolean'||!object(p.outcome)||p.outcome.period_end!==expected[i])return fail();
  const at={...query,period_end:expected[i]},outcome=checkedCashOutcome({cash_quality:{query:at,outcome:p.outcome}},at,view);
  const usable=(o:CashOutcome)=>o.values?.per_share.state==='available';
  const start=outcome.inputs.at(-1)?.period.start;
  const gap=!!previous&&(!usable(previous)||!usable(outcome)||!start||Date.parse(start)!==Date.parse(previous.period_end)+86400000);
  if(p.gap_before!==gap)return fail();previous=outcome;
 }
 return h as CashHistory;
}
