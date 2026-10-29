import type {EstimateSeries,EstimateSnapshot,OrdinaryEstimateView} from './ordinaryOverviewRead';
export type EarningsQuery={series:EstimateSeries;as_of_ms:number;known_ms:number;window_days:7|30|90;maximum_gap_days:number;near_zero:string;thresholds:{version:string;mild_percent:string;significant_percent:string}};
export type EarningsUnavailable='current_missing'|'history_insufficient'|'missing_value'|'stale'|'conflict'|'unavailable_source';
export type CurrentEstimate={status:'available';detail:{snapshot:EstimateSnapshot;date:string;gap_days:number}}|{status:'unavailable';detail:EarningsUnavailable};
export type EarningsComparison={algorithm:string;current:EstimateSnapshot;baseline:EstimateSnapshot;target_date:string;current_date:string;baseline_date:string;current_gap_days:number;baseline_gap_days:number;actual_interval_days:number;absolute_change:string;percent_change:string|null;percent_scale:number;change_kind:string;label:string|null};
export type EarningsOutcome={status:'comparable';detail:EarningsComparison}|{status:'unavailable';detail:EarningsUnavailable};
export type EarningsBundle={query:EarningsQuery;current:CurrentEstimate;changes:{query:EarningsQuery;outcome:EarningsOutcome}[]};
const object=(v:unknown):v is Record<string,any>=>!!v&&typeof v==='object'&&!Array.isArray(v);
const decimal=(v:unknown):v is string=>typeof v==='string'&&v.length<=96&&/^-?\d+(\.\d+)?$/.test(v);
const date=(v:unknown)=>typeof v==='string'&&/^\d{4}-\d{2}-\d{2}$/.test(v)&&Number.isFinite(Date.parse(v+'T00:00:00Z'))&&new Date(v+'T00:00:00Z').toISOString().slice(0,10)===v;
const reasons=['current_missing','history_insufficient','missing_value','stale','conflict','unavailable_source'];
const kinds=['percentage','near_zero_base','unchanged','negative_to_positive','positive_to_negative','negative_narrowed','negative_expanded','negative_to_zero','zero_to_positive','zero_to_negative'];
export const earningsSeriesKey=(s:EstimateSeries)=>JSON.stringify([s.scope.owner,s.scope.catalog,s.scope.entity,s.metric,s.fiscal_year,s.fiscal_end,s.fiscal_definition,s.currency,s.unit,s.accounting_basis,s.share_basis,s.provider,s.timezone]);
export function canonicalEarningsDecimal(value:string){
 if(!decimal(value))throw Error('请填写有效的十进制阈值。');
 const negative=value.startsWith('-'),[whole,fraction='']=value.replace(/^-/,'').split('.'),head=whole.replace(/^0+(?=\d)/,''),tail=fraction.replace(/0+$/,'');
 return (negative&&(head!=='0'||tail)?'-':'')+head+(tail?'.'+tail:'');
}
const queryKey=(q:EarningsQuery)=>JSON.stringify([earningsSeriesKey(q.series),q.as_of_ms,q.known_ms,q.window_days,q.maximum_gap_days,canonicalEarningsDecimal(q.near_zero),q.thresholds.version,canonicalEarningsDecimal(q.thresholds.mild_percent),canonicalEarningsDecimal(q.thresholds.significant_percent)]);
export function makeEarningsQuery(view:OrdinaryEstimateView,series:EstimateSeries,asof:number,known:number,nearZero:string,thresholds:EarningsQuery['thresholds']):EarningsQuery{
 if(series.scope.owner!==view.scope.owner||series.scope.catalog!==view.scope.catalog||series.scope.entity!==view.scope.entity||!view.snapshots.some(p=>earningsSeriesKey(p.series)===earningsSeriesKey(series)))throw Error('所选预期口径不属于当前来源。');
 if(!Number.isSafeInteger(asof)||!Number.isSafeInteger(known)||asof<=0||known<asof||known>view.checked_ms)throw Error('请核对估计时点和知识截止；不能晚于本次来源读取时间。');
 const threshold=canonicalEarningsDecimal(nearZero);if(threshold.startsWith('-'))throw Error('近零阈值不能为负数。');
 if(!thresholds.version.trim()||thresholds.version.length>96)throw Error('标签规则版本未明确。');
 return {series,as_of_ms:asof,known_ms:known,window_days:30,maximum_gap_days:7,near_zero:threshold,thresholds:{version:thresholds.version,mild_percent:canonicalEarningsDecimal(thresholds.mild_percent),significant_percent:canonicalEarningsDecimal(thresholds.significant_percent)}};
}
/** Accept only the core's query-bound results; never recompute financial changes here. */
export function checkedEarningsBundle(reply:unknown,expected:EarningsQuery,view:OrdinaryEstimateView):EarningsBundle{
 const fail=():never=>{throw Error('预期修正回执与当前来源、时点或口径不一致。');};
 if(!object(reply)||!object(reply.estimate_current)||!Array.isArray(reply.estimate_revisions))return fail();
 function sameQuery(value:unknown,wanted:EarningsQuery){try{return object(value)&&queryKey(value as EarningsQuery)===queryKey(wanted)}catch{return false;}}
 function snapshot(value:unknown):value is EstimateSnapshot{
  if(!object(value)||!object(value.series)||!object(value.series.scope))return false;
  let key:string;try{key=earningsSeriesKey(value.series as EstimateSeries)}catch{return false;}
  if(key!==earningsSeriesKey(expected.series)||value.observed_ms>expected.as_of_ms||value.recorded_ms>expected.known_ms)return false;
  const original=view.snapshots.find(p=>p.id===value.id);if(!original)return false;
  const fields=['id','observed_ms','recorded_ms','published_ms','source_record','document_sha256','value','analyst_count','quality'] as const;
  return fields.every(k=>Object.hasOwn(value,k)&&value[k]===original[k])&&earningsSeriesKey(original.series)===key;
 }
 function unavailable(value:unknown){return object(value)&&value.status==='unavailable'&&reasons.includes(value.detail);}
 const currentRecord=reply.estimate_current;if(!sameQuery(currentRecord.query,expected))return fail();const current=currentRecord.outcome;
 if(unavailable(current)&&current.detail==='history_insufficient')return fail();
 if(!unavailable(current)){
  if(!object(current)||current.status!=='available'||!object(current.detail)||!snapshot(current.detail.snapshot)||current.detail.snapshot.quality!=='available'||current.detail.snapshot.value===null||!date(current.detail.date)||!Number.isInteger(current.detail.gap_days)||current.detail.gap_days<0||current.detail.gap_days>expected.maximum_gap_days)return fail();
 }
 const windows=expected.series.metric==='fcf'?[30,90]:[7,30,90],seen=new Set<number>();
 if(reply.estimate_revisions.length!==windows.length)return fail();
 for(const record of reply.estimate_revisions){
  if(!object(record)||!object(record.query))return fail();const window=record.query.window_days;
  if(!windows.includes(window)||seen.has(window)||!sameQuery(record.query,{...expected,window_days:window}))return fail();seen.add(window);
  const outcome=record.outcome;if(unavailable(outcome))continue;
  if(!object(outcome)||outcome.status!=='comparable'||!object(outcome.detail))return fail();const detail=outcome.detail;
  if(detail.algorithm!=='estimate-revision-v1'||detail.percent_scale!==8||!snapshot(detail.current)||!snapshot(detail.baseline)||detail.current.id===detail.baseline.id||detail.current.quality!=='available'||detail.baseline.quality!=='available'||detail.current.value===null||detail.baseline.value===null||detail.current.observed_ms<=detail.baseline.observed_ms)return fail();
  if(!date(detail.target_date)||!date(detail.current_date)||!date(detail.baseline_date)||!Number.isInteger(detail.current_gap_days)||!Number.isInteger(detail.baseline_gap_days)||detail.current_gap_days<0||detail.current_gap_days>expected.maximum_gap_days||detail.baseline_gap_days<0||detail.baseline_gap_days>expected.maximum_gap_days||detail.actual_interval_days!==window+detail.baseline_gap_days-detail.current_gap_days||detail.actual_interval_days<=0)return fail();
  if(!decimal(detail.absolute_change)||detail.percent_change!==null&&!decimal(detail.percent_change)||!kinds.includes(detail.change_kind)||detail.label!==null&&!['strong_up','mild_up','stable','mild_down','strong_down'].includes(detail.label))return fail();
  if(!(expected.series.metric==='eps'&&window===30)&&detail.label!==null||detail.change_kind==='percentage'&&detail.percent_change===null||detail.change_kind!=='percentage'&&detail.percent_change!==null||detail.label!==null&&detail.percent_change===null)return fail();
  if(current.status!=='available'||current.detail.snapshot.id!==detail.current.id||current.detail.date!==detail.current_date||current.detail.gap_days!==detail.current_gap_days)return fail();
 }
 return {query:expected,current:current as CurrentEstimate,changes:reply.estimate_revisions as EarningsBundle['changes']};
}
