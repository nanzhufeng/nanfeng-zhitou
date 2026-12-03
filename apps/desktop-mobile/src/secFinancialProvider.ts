import {readAlibabaInlineReceipt,alibabaInlineSource} from './secAlibabaInline';
import {secIssuerProfile,type SecIssuerProfile} from './secIssuerProfiles';
import {captureSecFinancials,enrichArchivedSecFinancials,hasRecentSecFinancialCoverage,secSupplementConcepts,type SecInvoke} from './secFinancialCapture';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
const inflight=new Map<string,Promise<{body:string;fetchedMs:number}>>();
const DAY=86400000;
const checkedAt=new Map<string,number>(),failedAt=new Map<string,number>();
const remember=(map:Map<string,number>,key:string,now:number)=>{if(map.size>=128)map.delete(map.keys().next().value!);map.set(key,now);};
function receipt(profile:SecIssuerProfile,tag:string,invoke:SecInvoke){
 const key=profile.cik+'/'+tag,old=inflight.get(key);if(old)return old;
 const p=(async()=>{const result=await invoke('public_market_request',{request:{action:'secDisclosure',symbol:profile.ticker,range:tag}}) as {body:string;fetchedMs:number};
  if(typeof result?.body!=='string'||new TextEncoder().encode(result.body).length>1_048_576||!Number.isSafeInteger(result.fetchedMs)||result.fetchedMs<=0||result.fetchedMs>Date.now()+60000)throw Error('SEC官方回执或采集时点无法核对。');return result;
 })().finally(()=>inflight.delete(key));inflight.set(key,p);return p;
}
/** Ordinary public facts only. Archived bytes survive offline; no periodic quote-like polling. */
export async function refreshSecFinancials(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,invoke:SecInvoke,isCurrent=()=>true,now=Date.now()){
 const profile=secIssuerProfile(entry);
 if(!profile||!data.cashCaptureAllowed||!data.financialCaptureAllowed||!data.research||!data.cash)return data;
 const key=JSON.stringify([namespace,entry,data.cash.scope]);
 if(checkedAt.has(key)&&now-checkedAt.get(key)!>=0&&now-checkedAt.get(key)!<DAY||failedAt.has(key)&&now-failedAt.get(key)!>=0&&now-failedAt.get(key)!<300000)return data;
 const enriched=await enrichArchivedSecFinancials(namespace,entry,data,invoke,isCurrent);
 if(enriched!==data){remember(checkedAt,key,now);return enriched;}
 if(await hasRecentSecFinancialCoverage(data,now)){remember(checkedAt,key,now);return data;}
 const guard=()=>{if(!isCurrent())throw Error('公司或资料来源已切换。');};guard();
 try{
 const submissions=await receipt(profile,'submissions',invoke);guard();const concepts:Record<string,string>={};let observedMs=submissions.fetchedMs;
 // One bounded series. No retries or paid fallback; each field remains bound to its actual filing.
 for(const tag of [...new Set([...Object.values(profile.annualConcepts),...Object.values(secSupplementConcepts)].filter((tag):tag is string=>!!tag))]){const r=await receipt(profile,tag,invoke);guard();concepts[tag]=r.body;observedMs=Math.max(observedMs,r.fetchedMs);}
 let issuerInline;
 if(profile.cik==='0001577552'){const r=await receipt(profile,'annual-inline-2026',invoke);guard();issuerInline=await readAlibabaInlineReceipt(r.body);guard();observedMs=Math.max(observedMs,r.fetchedMs);const recent=JSON.parse(submissions.body).filings?.recent;if(!recent?.accessionNumber?.includes(alibabaInlineSource.accession))throw Error('阿里原件尚未匹配SEC申报目录。');}
 const result=await captureSecFinancials(namespace,entry,data,{submissions:submissions.body,concepts,observedMs,...(issuerInline?{issuerInline}:{})},invoke,isCurrent);guard();remember(checkedAt,key,now);failedAt.delete(key);return result;
 }catch(error){if(isCurrent())remember(failedAt,key,now);throw error;}
}
