import {canonicalEarningsDecimal} from './earningsRevisionRead';
import type {EstimateSeries,EstimateSnapshot,OrdinaryOverviewData} from './ordinaryOverviewRead';
import {checkedOrdinaryOverview} from './ordinaryOverviewRead';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {utcInputMillis} from './reportingUtc';
export type EstimateCaptureDraft=Omit<EstimateSnapshot,'recorded_ms'>;
export type EstimateCaptureFields={source:string;metric:'eps'|'revenue';year:string;end:string;definition:string;currency:string;unit:string;accounting:string;shares:string;provider:string;timezone:string;observed:string;published:string;value:string;analysts:string;quality:EstimateSnapshot['quality']};
export const emptyEstimateCapture=():EstimateCaptureFields=>({source:'',metric:'eps',year:'',end:'',definition:'',currency:'',unit:'',accounting:'',shares:'',provider:'',timezone:'',observed:'',published:'',value:'',analysts:'',quality:'available'});
export function estimateOriginals(data:OrdinaryOverviewData){return data.research?.facts.filter(row=>row.kind==='original').map(row=>row.fact)??[];}
const text=(value:string,max:number)=>{if(!value||new TextEncoder().encode(value).length>max||value!==value.trim()||/[\x00-\x1f\x7f]/.test(value))throw Error('请完整填写原文口径，前后不留空格。');return value;};
const ordered=(value:unknown):unknown=>Array.isArray(value)?value.map(ordered):value&&typeof value==='object'?Object.fromEntries(Object.entries(value).sort(([a],[b])=>a<b?-1:a>b?1:0).map(([key,value])=>[key,ordered(value)])):value;
export async function buildEstimateCapture(data:OrdinaryOverviewData,fields:EstimateCaptureFields,now:number):Promise<EstimateCaptureDraft>{
 if(data.loading||!data.estimateCaptureAllowed||!data.estimates||!data.research)throw Error('当前来源未允许记录快照。');
 const original=estimateOriginals(data).find(row=>row.id===fields.source),scope={owner:data.estimates.scope.owner,catalog:data.estimates.scope.catalog,entity:data.estimates.scope.entity};
 if(!original||!['owner','catalog','entity'].every(key=>original.scope?.[key]===scope[key as keyof typeof scope])||! /^[a-f0-9]{32}$/.test(original.id)||! /^[a-f0-9]{64}$/i.test(original.document_sha256)||original.collected_ms>now)throw Error('请选择同一证券已核对的原文。');
 const end=text(fields.end,10);if(!/^\d{4}-\d{2}-\d{2}$/.test(end)||end<'1970-01-01'||!Number.isFinite(Date.parse(end+'T00:00:00Z'))||new Date(end+'T00:00:00Z').toISOString().slice(0,10)!==end)throw Error('请核对财年结束日。');
 const currency=text(fields.currency,3);if(!/^[A-Z]{3}$/.test(currency))throw Error('请使用原文三位大写报告币种。');
 const timezone=text(fields.timezone,128);try{new Intl.DateTimeFormat('zh-CN',{timeZone:timezone});}catch{throw Error('请填写有效的来源 IANA 时区。');}
 const timestamp=(value:string)=>{const raw=utcInputMillis(value),result=Number(raw);if(!raw||!Number.isSafeInteger(result)||result<0||result>now)throw Error('来源时间须明确填写且不能晚于当前时间。');return result;};
 const value=fields.value===''?null:canonicalEarningsDecimal(fields.value);
 if(fields.value!==''&&value===null||fields.quality==='available'&&value===null)throw Error('可读来源须填写原始十进制值，缺失不能填零。');
 if(value!==null){const pieces=value.replace('-','').split('.');if((pieces[1]?.length??0)>28||BigInt(pieces.join(''))>79228162514264337593543950335n)throw Error('原数值超出当前十进制读取范围。');}
 if(!['available','missing','stale','conflict','unavailable'].includes(fields.quality))throw Error('请核对来源状态。');
 const analysts=fields.analysts===''?null:Number(fields.analysts);if(analysts!==null&&(!/^\d+$/.test(fields.analysts)||!Number.isSafeInteger(analysts)||analysts>4294967295))throw Error('分析师人数须为原文提供的非负整数。');
 const series:EstimateSeries={scope,metric:fields.metric,fiscal_year:text(fields.year,64),fiscal_end:end,fiscal_definition:text(fields.definition,256),currency,unit:text(fields.unit,64),accounting_basis:text(fields.accounting,128),share_basis:text(fields.shares,128),provider:text(fields.provider,128),timezone};
 if(!['eps','revenue'].includes(series.metric))throw Error('当前仅记录每股盈利与收入预期。');
 const body={series,observed_ms:timestamp(fields.observed),published_ms:fields.published===''?null:timestamp(fields.published),source_record:original.id as string,document_sha256:original.document_sha256 as string,value,analyst_count:analysts,quality:fields.quality};
 // Same source, exact observation and exact content have one immutable identity, including after an interrupted UI session.
 const digest=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(JSON.stringify(ordered(['ordinary-estimate-capture-v1',body]))));
 const id=Array.from(new Uint8Array(digest),value=>value.toString(16).padStart(2,'0')).join('').slice(0,32);
 return {id,...body};
}
export function sameEstimateCapture(snapshot:EstimateSnapshot,draft:EstimateCaptureDraft){
 const keys:readonly(keyof EstimateSeries)[]=['scope','metric','fiscal_year','fiscal_end','fiscal_definition','currency','unit','accounting_basis','share_basis','provider','timezone'];
 return keys.every(key=>key==='scope'?['owner','catalog','entity'].every(k=>snapshot.series.scope[k as keyof typeof snapshot.series.scope]===draft.series.scope[k as keyof typeof draft.series.scope]):snapshot.series[key]===draft.series[key])&&snapshot.id===draft.id&&snapshot.observed_ms===draft.observed_ms&&snapshot.published_ms===draft.published_ms&&snapshot.source_record===draft.source_record&&snapshot.document_sha256===draft.document_sha256&&snapshot.quality===draft.quality&&snapshot.analyst_count===draft.analyst_count&&canonicalEarningsDecimal(snapshot.value??'')===canonicalEarningsDecimal(draft.value??'');
}
export function checkedEstimateCapture(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,draft:EstimateCaptureDraft,result:unknown):EstimateSnapshot{
 const response=result as {estimate_capture?:{snapshot?:EstimateSnapshot;inserted?:boolean}},receipt=response?.estimate_capture,point=receipt?.snapshot;
 if(typeof receipt?.inserted!=='boolean'||!point||!Number.isSafeInteger(point.recorded_ms)||point.recorded_ms>Date.now()+5000||point.observed_ms>point.recorded_ms)throw Error('快照保存回执无法核对。');
 const checked=checkedOrdinaryOverview(namespace,entry,{securities:[data.security],research_view:data.research,valuation_view:data.valuation,estimate_view:{scope:draft.series.scope,checked_ms:point.recorded_ms,snapshots:[point]}});
 const snapshot=checked.estimates?.snapshots[0];if(!snapshot||!sameEstimateCapture(snapshot,draft))throw Error('快照保存回执与已确认内容不一致。');return snapshot;
}
