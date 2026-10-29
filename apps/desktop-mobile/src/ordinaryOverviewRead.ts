import {checkedFinancialSupplementView,type FinancialSupplementView} from './companyFinancialSupplement';
import type {Security} from './Ledger';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import type {ResearchView} from './ResearchPanel';
import type {ValuationView} from './ValuationPanel';
import {ordinarySecurityDeclaration,checkedOrdinarySecurity} from './ordinarySecurityIdentity';
import {checkedCashView,type CashView} from './cashQualityRead';
export type EstimateSeries={scope:Scope;metric:'eps'|'revenue'|'fcf';fiscal_year:string;fiscal_end:string;fiscal_definition:string;currency:string;unit:string;accounting_basis:string;share_basis:string;provider:string;timezone:string};
export type EstimateSnapshot={id:string;series:EstimateSeries;observed_ms:number;recorded_ms:number;published_ms:number|null;source_record:string;document_sha256:string;value:string|null;analyst_count:number|null;quality:'available'|'missing'|'stale'|'conflict'|'unavailable'};
export type OrdinaryEstimateView={scope:Scope;checked_ms:number;snapshots:EstimateSnapshot[]};
export type OrdinaryOverviewData={financial?:FinancialSupplementView|null;financialCaptureAllowed?:boolean;financialError?:string;key:string;security:Security|null;research:ResearchView|null;valuation:ValuationView|null;estimates:OrdinaryEstimateView|null;estimateCaptureAllowed:boolean;cash:CashView|null;cashCaptureAllowed:boolean;cashError:string;researchError:string;valuationError:string;estimateError:string;loading:boolean};
type Scope={owner:string;catalog:string;entity:string};
const object=(value:unknown):value is Record<string,any>=>Boolean(value)&&typeof value==='object'&&!Array.isArray(value);
const sameScope=(value:unknown,scope:Scope)=>object(value)&&value.owner===scope.owner&&value.catalog===scope.catalog&&value.entity===scope.entity;
export const ordinaryOverviewKey=(namespace:string,entry:OrdinarySecurity)=>JSON.stringify([namespace,ordinarySecurityDeclaration(entry)]);
export const emptyOrdinaryOverview=(key:string):OrdinaryOverviewData=>({key,security:null,research:null,valuation:null,estimates:null,estimateCaptureAllowed:false,cash:null,cashCaptureAllowed:false,cashError:'',researchError:'',valuationError:'',estimateError:'',loading:true});
function checkedEstimates(value:unknown,mapped:Security,research:ResearchView|null,valuation:ValuationView|null):OrdinaryEstimateView|null{
 if(!object(value)||!object(value.scope)||typeof value.scope.owner!=='string'||!value.scope.owner||value.scope.catalog!==mapped.catalog||value.scope.entity!==mapped.instrument||!Array.isArray(value.snapshots)||value.snapshots.length>10000)return null;
 const scope=value.scope as Scope,time=(v:unknown)=>typeof v==='number'&&Number.isSafeInteger(v)&&v>=0&&v<=253402300799999;
 if(!time(value.checked_ms)||research&&research.scope.owner!==scope.owner||valuation&&valuation.scope.owner!==scope.owner)return null;
 // Each visible point must retain a matching original; a broken research read
 // cannot turn unverified financial history into an empty successful result.
 if(!research&&value.snapshots.length)return null;
 const originals=research?.facts.filter(row=>row.kind==='original').map(row=>row.fact as any)??[];
 const ids=new Set<string>();
 for(const point of value.snapshots){
  if(!object(point)||typeof point.id!=='string'||! /^[0-9a-f]{32}$/.test(point.id)||ids.has(point.id)||!object(point.series)||!sameScope(point.series.scope,scope))return null;
  ids.add(point.id);const series=point.series;
  if(!['eps','revenue','fcf'].includes(series.metric)||!['fiscal_year','fiscal_end','fiscal_definition','currency','unit','accounting_basis','share_basis','provider','timezone'].every(k=>typeof series[k]==='string'&&series[k].trim()&&series[k].length<=128))return null;
  if(! /^[A-Z]{3}$/.test(series.currency)||! /^\d{4}-\d{2}-\d{2}$/.test(series.fiscal_end))return null;
  try{if(new Date(series.fiscal_end+'T00:00:00Z').toISOString().slice(0,10)!==series.fiscal_end)return null;new Intl.DateTimeFormat('zh-CN',{timeZone:series.timezone});}catch{return null;}
  if(typeof point.source_record!=='string'||! /^[0-9a-f]{32}$/.test(point.source_record)||typeof point.document_sha256!=='string'||! /^[0-9a-f]{64}$/i.test(point.document_sha256))return null;
  if(!time(point.observed_ms)||!time(point.recorded_ms)||point.recorded_ms>value.checked_ms||point.published_ms!==null&&!time(point.published_ms)||!['available','missing','stale','conflict','unavailable'].includes(point.quality))return null;
  if(point.value!==null&&(typeof point.value!=='string'||point.value.length>96||! /^-?\d+(\.\d+)?$/.test(point.value))||point.quality==='available'&&point.value===null||point.analyst_count!==null&&(!Number.isInteger(point.analyst_count)||point.analyst_count<0||point.analyst_count>4294967295))return null;
  if(!originals.some(original=>original.id===point.source_record&&sameScope(original.scope,scope)&&original.document_sha256===point.document_sha256&&original.collected_ms<=point.recorded_ms))return null;
 }
 return value as OrdinaryEstimateView;
}
export function checkedOrdinaryOverview(namespace:string,entry:OrdinarySecurity,result:unknown):OrdinaryOverviewData{
 if(!object(result))throw Error('普通概览回执无法核对。');
 const mapped=checkedOrdinarySecurity(entry,result.securities);
 const matches=(scope:unknown):scope is Scope=>object(scope)&&typeof scope.owner==='string'&&Boolean(scope.owner)&&scope.catalog===mapped.catalog&&scope.entity===mapped.instrument;
 const scopedFacts=(facts:unknown,scope:Scope,valueKey:'fact'|'value')=>Array.isArray(facts)&&facts.every(row=>object(row)&&(valueKey==='fact'?['original','evidence','candidate','publication']:['candidate','publication','observation']).includes(row.kind)&&object(row[valueKey])&&sameScope(row.kind==='publication'?row[valueKey].frozen_candidate?.scope:row[valueKey].scope,scope));
 const r=result.research_view,v=result.valuation_view;
 const research=object(r)&&matches(r.scope)&&scopedFacts(r.facts,r.scope,'fact')&&Array.isArray(r.questions)&&object(r.report)&&Array.isArray(r.report.publications)&&Array.isArray(r.report.decisions)?r as ResearchView:null;
 const valuation=object(v)&&matches(v.scope)&&scopedFacts(v.facts,v.scope,'value')&&Array.isArray(v.research)&&Array.isArray(v.calculations)&&Array.isArray(v.reports)&&(!research||v.scope.owner===research.scope.owner)?v as ValuationView:null;
 const estimates=checkedEstimates(result.estimate_view,mapped,research,valuation);
 const scope=research?.scope??valuation?.scope;
 const cash=scope?checkedCashView(result.cash_view,scope,research?.facts.filter(row=>row.kind==='original').map(row=>row.fact)??[]):null;
 const financial=checkedFinancialSupplementView(result.financial_view,cash);
 return {financial,financialCaptureAllowed:result.financial_capture_allowed===true&&Boolean(financial&&cash&&research)&&entry.kind==='stock',financialError:financial?'':typeof result.financial_error==='string'?result.financial_error:'补充财报来源尚未核对。',key:ordinaryOverviewKey(namespace,entry),security:mapped,research,valuation,estimates,cash,cashCaptureAllowed:result.cash_capture_allowed===true&&Boolean(cash&&research)&&entry.kind==='stock',cashError:cash?'':typeof result.cash_error==='string'?result.cash_error:'现金财报来源待读取或范围无法核实。',estimateCaptureAllowed:result.estimate_capture_allowed===true&&Boolean(estimates&&research)&&entry.kind==='stock',loading:false,researchError:research?'':typeof result.research_error==='string'&&result.research_error?result.research_error:'研究资料读取失败或范围无法核实，不能据此判断没有研究。',valuationError:valuation?'':typeof result.valuation_error==='string'&&result.valuation_error?result.valuation_error:'估值与机会读取失败或范围无法核实，当前结果未知。',estimateError:estimates?'':typeof result.estimate_error==='string'&&result.estimate_error?result.estimate_error:result.estimate_view===undefined?'当前版本尚未返回盈利预期来源。':'盈利预期来源或范围无法核实，历史保持未知。'};
}
/** Archive presence is not a current indicator, a safety margin or a review verdict. */
export function ordinaryReviewSummary(data:OrdinaryOverviewData){
 const research=data.research?.facts.filter(row=>row.kind==='publication')??[],valuation=data.valuation?.facts.filter(row=>row.kind==='publication')??[];
 return {researchVersions:data.research?research.length:null,valuationVersions:data.valuation?valuation.length:null,
  researchLabel:data.loading?'待读取':!data.research?'无法核对':research.length?'已归档 · 待复核':'暂无正式研究',
  valuationLabel:data.loading?'待读取':!data.valuation?'无法核对':valuation.length?'已归档 · 需审阅':'暂无正式估值'};
}
