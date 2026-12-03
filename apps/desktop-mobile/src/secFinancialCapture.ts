import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import {alibabaInlineSource,alibabaInlineAmounts,checkedAlibabaInline,decodeSecArchive,secGzip,type AlibabaInline} from './secAlibabaInline';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {checkedOrdinaryOverview} from './ordinaryOverviewRead';
import {readSecAnnualDisclosure,readSecDecimalAnnualDisclosure,readSecInstantDisclosure,readSecQuarterDisclosure} from './secDisclosures';
import {cashCanonical,checkedCashSnapshot,type CashSnapshot} from './cashQualityRead';
import type {CashCaptureDraft} from './cashCapture';
import {financialSupplementId,type FinancialSupplementDraft,type FinancialField} from './companyFinancialSupplement';
export type SecCaptureReceipts={submissions:string;concepts:Record<string,string>;observedMs:number;issuerInline?:AlibabaInline};
import {secIssuerProfile,secProviderName,secSupplementConcepts} from './secIssuerProfiles';
export {secAnnualConcepts,secSupplementConcepts} from './secIssuerProfiles';
export const supportsSecFinancials=(entry:Pick<OrdinarySecurity,'symbol'|'venue'|'currency'|'kind'>)=>!!secIssuerProfile(entry);
function profileFor(data:OrdinaryOverviewData){const profile=data.security&&secIssuerProfile(data.security);if(!profile)throw Error('当前公司与SEC披露身份不一致。');return profile;}
async function hash(raw:Uint8Array){return [...new Uint8Array(await crypto.subtle.digest('SHA-256',raw as Uint8Array<ArrayBuffer>))].map(v=>v.toString(16).padStart(2,'0')).join('');}
const digest=(value:unknown)=>hash(new TextEncoder().encode(cashCanonical(value)));
// Only one history invocation owns this work. Never reuse across identities,
// receipt revisions, publication cutoffs, or annual/quarter interpretations.
function captureWork(){
 const values=new Map<string,unknown>();
 return <T>(key:string,read:()=>T):T=>{if(!values.has(key))values.set(key,read());return values.get(key) as T;};
}
/** Only an exact filing/interval match may contribute a field. Missing concepts stay missing. */
export async function buildSecFinancialCapture(data:OrdinaryOverviewData,receipts:SecCaptureReceipts,periodEnd?:string,kind:'annual'|'independent_quarter'='annual'){
 return buildSecFinancialPeriod(data,receipts,periodEnd,kind,captureWork());
}
async function buildSecFinancialPeriod(data:OrdinaryOverviewData,receipts:SecCaptureReceipts,periodEnd:string|undefined,kind:'annual'|'independent_quarter',once:ReturnType<typeof captureWork>){
 if(data.loading||!data.security||!supportsSecFinancials(data.security)||!data.cashCaptureAllowed||!data.research||!data.cash)throw Error('当前公司或资料来源不允许采集SEC财报。');
 const profile=profileFor(data),annualConcepts=profile.annualConcepts,tag=annualConcepts.operating!,raw=receipts.concepts[tag];if(!raw)throw Error('SEC经营现金流原回执缺失。');
 const quarter=kind==='independent_quarter',read=quarter?readSecQuarterDisclosure:readSecAnnualDisclosure;
 const report=once('operating',()=>read(receipts.submissions,raw,profile.ticker,{tag,unit:profile.currency,issuer:profile},receipts.observedMs)),latest=report.annual.at(-1),point=periodEnd?report.annual.find(p=>p.end===periodEnd):latest;
 if(!latest||latest.publishedMs===undefined||!point||point.publishedMs===undefined)throw Error('SEC年度原申报的实际发布时间尚未核对。');
 const amounts:Record<string,string|null>={};
 const inlineSupplement:Partial<Record<FinancialField,string>>={};
 for(const [field,concept] of Object.entries(annualConcepts)){
  const text=concept?receipts.concepts[concept]:undefined;if(!text){amounts[field]=null;continue;}
  const facts=once('annual:'+field,()=>read(receipts.submissions,text,profile.ticker,{tag:concept!,unit:field==='diluted_shares'?'shares':profile.currency,issuer:profile},receipts.observedMs));
  const match=facts.annual.find(p=>p.start===point.start&&p.end===point.end&&p.accession===point.accession&&p.publishedMs===point.publishedMs);
  amounts[field]=match?.value??null;
 }
 if(receipts.issuerInline){
  if(quarter||profile.cik!=='0001577552')throw Error('阿里原件不适用于当前公司或季度。');
  const inline=await once('issuer-inline',()=>checkedAlibabaInline(receipts.issuerInline!));
  const rows=once('issuer-inline-facts',()=>alibabaInlineAmounts(inline.body));
  if(point.accession===alibabaInlineSource.accession){const row=rows.find(p=>p.start===point.start&&p.end===point.end);amounts.cash_capex=row?.cash_capex??null;amounts.share_compensation=row?.share_compensation??null;for(const field of ['cost_of_revenue','income_tax'] as const)if(row?.[field]!==undefined)inlineSupplement[field]=row[field];}
 }
 // Archive the complete official response bytes, source URLs and exact selection;
 // transport observation time is kept in the immutable OriginalReport, not publication time.
 const scope=data.cash.scope,research=data.research;
 const original=await once('original',async()=>{
 let document=new TextEncoder().encode(JSON.stringify({format:quarter?'sec-quarter-concepts-v1':'sec-annual-concepts-v1',cik:report.cik,ticker:report.ticker,latest_accession:latest.accession,latest_form:latest.form,latest_filed:latest.filed,latest_period:{start:latest.start,end:latest.end},...(profile.listingBinding?{listing_binding:profile.listingBinding}:{}),...(receipts.issuerInline?{issuer_inline:receipts.issuerInline}:{}),submissions:{url:`https://data.sec.gov/submissions/CIK${profile.cik}.json`,body:receipts.submissions},concepts:Object.keys(receipts.concepts).sort().map(tag=>({url:`https://data.sec.gov/api/xbrl/companyconcept/CIK${profile.cik}/us-gaap/${tag}.json`,body:receipts.concepts[tag]}))}));
 if(receipts.issuerInline)document=await secGzip(document) as Uint8Array<ArrayBuffer>;
 if(document.length>1_048_576)throw Error('SEC原件超过1MiB，未截断归档。');
 const sha=await hash(document),id=(await digest([quarter?'sec-quarter-original-v1':'sec-annual-original-v1',scope,sha])).slice(0,32);
 const existing=research.facts.find(f=>f.kind==='original'&&f.fact.id===id);
 const original=existing??{kind:'original' as const,fact:{id,scope:{...scope},canonical_source:{archive:`SEC EDGAR多期原回执 · CIK${profile.cik} · 最新${latest.accession} · ${latest.filed}`},published_ms:latest.publishedMs,collected_ms:receipts.observedMs,document:Array.from(document),document_sha256:sha}};
 if(original.kind!=='original'||original.fact.document_sha256!==sha||cashCanonical(original.fact.scope)!==cashCanonical(scope)||original.fact.collected_ms>receipts.observedMs)throw Error('SEC原件标识或本机时点冲突，原记录保留。');
 return original;
 });
 const id=original.fact.id,sha=original.fact.document_sha256;
 const body={series:{scope:{...scope},currency:profile.currency,accounting_basis:'US GAAP consolidated',share_basis:profile.shareBasis,fiscal_definition:profile.fiscalDefinition,provider:secProviderName(profile),income_comparable:profile.incomeComparable},period:{start:point.start,end:point.end,fiscal_year:point.fiscalLabel,kind},amount_scale:'units' as const,share_scale:'units' as const,operating:amounts.operating,cash_capex:amounts.cash_capex,diluted_shares:amounts.diluted_shares,share_compensation:amounts.share_compensation,net_income:amounts.net_income,revenue:amounts.revenue,source_record:id,document_sha256:sha,observed_ms:original.fact.collected_ms,published_ms:point.publishedMs,quality:'available' as const};
 const cash:CashCaptureDraft={id:(await digest(['ordinary-cash-capture-v1',body])).slice(0,32),...body};
 if(!checkedCashSnapshot({...cash,recorded_ms:receipts.observedMs},scope,receipts.observedMs,[original.fact]))throw Error('SEC财报口径或精度无法核对，未保存。');
 const values:Partial<Record<FinancialField,string>>={...inlineSupplement};if(amounts.operating_income!==null)values.operating_income=amounts.operating_income;
 for(const [field,tag] of Object.entries(secSupplementConcepts)){
  const raw=receipts.concepts[tag];if(!raw)continue;const eps=field.endsWith('_eps');
  const points=once('supplement:'+field,()=>quarter?readSecQuarterDisclosure(receipts.submissions,raw,profile.ticker,{tag,unit:eps?profile.currency+'/shares':profile.currency,issuer:profile},receipts.observedMs,eps,!eps).annual:eps?readSecDecimalAnnualDisclosure(receipts.submissions,raw,profile.ticker,{tag,unit:profile.currency+'/shares',issuer:profile},receipts.observedMs).annual:readSecInstantDisclosure(receipts.submissions,raw,profile.ticker,{tag,unit:profile.currency,issuer:profile},receipts.observedMs).points);
  const match=points.find(p=>p.end===point.end&&p.accession===point.accession&&p.publishedMs===point.publishedMs&&(!eps||'start' in p&&p.start===point.start));
  if(match)values[field as FinancialField]=match.value;
 }
 let supplement:FinancialSupplementDraft|null=null;
 if(Object.keys(values).length){
  const existing=data.financial?.supplements.filter(p=>p.draft.cash_snapshot_id===cash.id)??[];
  const previousIds=new Set(existing.map(p=>p.draft.previous_id).filter(Boolean)),tips=existing.filter(p=>!previousIds.has(p.draft.id));
  if(existing.length&&tips.length!==1)throw Error('补充财报更正链不唯一，原记录保留。');
  const prior=tips[0]?.draft;
  // Add newly readable source fields only. Never overwrite manual values or
  // restore a field explicitly removed by an earlier correction.
  const additions=Object.fromEntries(Object.entries(values).filter(([field])=>!existing.some(p=>field in p.draft.values)));
  if(prior&&!Object.keys(additions).length)supplement=prior;
  else {const merged=prior?{...additions,...prior.values}:values;
   const body={scope:{...scope},cash_snapshot_id:cash.id,previous_id:prior?.id??null,values:merged,eps:prior?.eps??(merged.basic_eps!==undefined||merged.diluted_eps!==undefined?{accounting:'reported' as const,unit:'currency_per_share' as const}:null)};
   supplement={id:await financialSupplementId(body),...body};
  }
 }
 return {original,cash,supplement};
}
/** Five actual fiscal endpoints; no interpolation or quarter/YTD subtraction. */
export async function buildSecFinancialHistory(data:OrdinaryOverviewData,receipts:SecCaptureReceipts,kind:'annual'|'independent_quarter'='annual'){
 const once=captureWork();
 const read=kind==='independent_quarter'?readSecQuarterDisclosure:readSecAnnualDisclosure;
 const profile=profileFor(data),annualConcepts=profile.annualConcepts,tag=annualConcepts.operating!,report=once('operating',()=>read(receipts.submissions,receipts.concepts[tag]??'',profile.ticker,{tag,unit:profile.currency,issuer:profile},receipts.observedMs)),latest=report.annual.at(-1);
 if(!latest){if(kind==='independent_quarter')return [];throw Error('SEC尚无可核对年度。');}
 const cutoff=Number(latest.end.slice(0,4))-5;
 const periods=report.annual.filter(p=>Number(p.end.slice(0,4))>cutoff&&p.publishedMs!==undefined).reverse();
 const plans=[];for(const p of periods)plans.push(await buildSecFinancialPeriod(data,receipts,p.end,kind,once));return plans;
}

export type SecInvoke=(command:string,args:{request:unknown})=>Promise<unknown>;
async function selectionSignature(data:OrdinaryOverviewData,receipts:SecCaptureReceipts,kind:'annual'|'independent_quarter'){
 const plans=await buildSecFinancialHistory(data,receipts,kind),profile=profileFor(data),tag=profile.annualConcepts.operating!;
 const disclosures=(kind==='annual'?readSecAnnualDisclosure:readSecQuarterDisclosure)(receipts.submissions,receipts.concepts[tag],profile.ticker,{tag,unit:profile.currency,issuer:profile},receipts.observedMs);
 return cashCanonical(plans.map(p=>{
  const {id:_,source_record:__,document_sha256:___,observed_ms:____,...cash}=p.cash;
  const point=disclosures.annual.find(v=>v.end===p.cash.period.end)!;
  return {cash,accession:point.accession,filed:point.filed,values:p.supplement?.values??null,eps:p.supplement?.eps??null};
 }));
}
/** Whole API responses change for insider filings and descriptions. Only a changed
 * selected disclosure may add another immutable annual archive to the 16MiB Store. */
async function reuseUnchangedDisclosure(data:OrdinaryOverviewData,live:SecCaptureReceipts,kind:'annual'|'independent_quarter'){
 const profile=profileFor(data),sourceIds=new Set(data.cash?.snapshots.filter(p=>p.series.provider===secProviderName(profile)).map(p=>p.source_record));
 const originals=data.research?.facts.filter(f=>f.kind==='original'&&sourceIds.has(f.fact.id)).reverse()??[];
 if(!originals.length)return live;const signature=await selectionSignature(data,live,kind);
 for(const fact of originals){
  if(fact.kind!=='original'||fact.fact.collected_ms>live.observedMs)continue;
  try{
   const bytes=Uint8Array.from(fact.fact.document);if(await hash(bytes)!==fact.fact.document_sha256)continue;
   const {archive}=await decodeSecArchive(bytes);
   if(profile.cik==='0001577552'&&!archive.issuer_inline)continue;
   if(archive.format!==(kind==='annual'?'sec-annual-concepts-v1':'sec-quarter-concepts-v1')||archive.cik!==profile.cik||cashCanonical(archive.listing_binding??null)!==cashCanonical(profile.listingBinding??null)||typeof archive.submissions?.body!=='string'||!Array.isArray(archive.concepts)||archive.concepts.length>12)continue;
   const concepts:Record<string,string>={};for(const c of archive.concepts){const m=typeof c.url==='string'?new RegExp(`^https://data\\.sec\\.gov/api/xbrl/companyconcept/CIK${profile.cik}/us-gaap/([A-Za-z]+)\\.json$`).exec(c.url):null;if(!m||typeof c.body!=='string'||concepts[m[1]])throw Error();concepts[m[1]]=c.body;}
   const old={submissions:archive.submissions.body,concepts,observedMs:fact.fact.collected_ms,...(archive.issuer_inline?{issuerInline:archive.issuer_inline}:{})};
   if(await selectionSignature(data,old,kind)===signature)return old;
  }catch{/* This archive is not a matching SEC selection; retain it and inspect the next original. */}
 }
 return live;
}
/** Resume the existing append-only owners in order. A lost receipt is resolved by readback, never a replacement write. */
async function captureSecFinancialSeries(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,receipts:SecCaptureReceipts,invoke:SecInvoke,isCurrent:()=>boolean,kind:'annual'|'independent_quarter'){
 receipts=await reuseUnchangedDisclosure(data,receipts,kind);
 const plans=await buildSecFinancialHistory(data,receipts,kind),plan=plans[0],security=ordinarySecurityDeclaration(entry);
 if(!plan)return data;
 if(!supportsSecFinancials(entry))throw Error('所选公司与SEC范围不一致。');
 const guard=()=>{if(!isCurrent())throw Error('资料来源已切换，停止后续采集。');};
 const read=async()=>checkedOrdinaryOverview(namespace,entry,await readOrdinaryOverview({request:{namespace,security}},invoke));
 guard();
 if(!data.research!.facts.some(f=>f.kind==='original'&&f.fact.id===plan.original.fact.id)){
  try{await invoke('ordinary_research_action',{request:{namespace,security,operation:{action:'research_save',fact:plan.original,authorized:true}}});}catch(error){guard();const found=await read();if(!found.research?.facts.some(f=>f.kind==='original'&&cashCanonical(f)===cashCanonical(plan.original)))throw error;}
 }
 guard();
 for(const plan of plans){
 const existing=data.cash!.snapshots.find(p=>p.id===plan.cash.id);
 if(!existing){try{await invoke('ordinary_cash_capture',{request:{namespace,security,draft:plan.cash,confirmed:true}});}catch(error){guard();const found=await read();if(!found.cash?.snapshots.some(p=>p.id===plan.cash.id))throw error;}}
 guard();
 if(plan.supplement&&!data.financial?.supplements.some(p=>p.draft.id===plan.supplement!.id)){
  if(!data.financialCaptureAllowed)throw Error('当前来源不允许保存补充财报。');
  try{await invoke('ordinary_financial_capture',{request:{namespace,security,draft:plan.supplement,confirmed:true}});}catch(error){guard();const found=await read();if(!found.financial?.supplements.some(p=>p.draft.id===plan.supplement!.id))throw error;}
 }
 }
 guard();const result=await read();guard();
 for(const plan of plans){
 const stored=result.cash?.snapshots.find(p=>p.id===plan.cash.id);if(!stored||!sameDraft(stored,plan.cash)||!result.research?.facts.some(f=>f.kind==='original'&&cashCanonical(f)===cashCanonical(plan.original))||plan.supplement&&!result.financial?.supplements.some(p=>cashCanonical(p.draft)===cashCanonical(plan.supplement)))throw Error('SEC采集保存结果未完整读回，原记录保留。');
 }
 return result;
}
function sameDraft(point:CashSnapshot,draft:CashCaptureDraft){const {recorded_ms:_,...body}=point;return cashCanonical(body)===cashCanonical(draft);}

/** Enrich only existing Alibaba parents from their byte-verified archived filing.
 * This path never requests a source or creates a replacement original/cash snapshot. */
export async function enrichArchivedSecFinancials(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,invoke:SecInvoke,isCurrent=()=>true){
 const profile=secIssuerProfile(entry);if(profile?.cik!=='0001577552'||!data.cashCaptureAllowed||!data.financialCaptureAllowed||!data.cash||!data.research)return data;
 const sourceIds=new Set(data.cash.snapshots.filter(p=>p.series.provider===secProviderName(profile)).map(p=>p.source_record));
 for(const fact of [...data.research.facts].reverse()){
  if(fact.kind!=='original'||!sourceIds.has(fact.fact.id))continue;
  const bytes=Uint8Array.from(fact.fact.document);if(await hash(bytes)!==fact.fact.document_sha256)throw Error('已归档财报原件校验失败，原记录保留。');
  const {archive}=await decodeSecArchive(bytes);
  if(archive.format!=='sec-annual-concepts-v1'||archive.cik!==profile.cik||!archive.issuer_inline||cashCanonical(archive.listing_binding??null)!==cashCanonical(profile.listingBinding??null))continue;
  if(typeof archive.submissions?.body!=='string'||!Array.isArray(archive.concepts)||archive.concepts.length>12)throw Error('已归档财报来源不完整。');
  const concepts:Record<string,string>={};for(const c of archive.concepts){const tag=c.url?.split('/').at(-1)?.replace(/\.json$/,'');if(typeof tag!=='string'||typeof c.body!=='string'||concepts[tag])throw Error('已归档财报字段无法核对。');concepts[tag]=c.body;}
  const receipts={submissions:archive.submissions.body,concepts,observedMs:fact.fact.collected_ms,issuerInline:archive.issuer_inline};
  const plans=await buildSecFinancialHistory(data,receipts);
  if(!plans.length||!plans.every(p=>p.original.fact.id===fact.fact.id&&data.cash!.snapshots.some(s=>sameDraft(s,p.cash))))continue;
  if(!plans.some(p=>p.supplement&&!data.financial?.supplements.some(s=>s.draft.id===p.supplement!.id)))continue;
  if(!isCurrent())throw Error('公司或资料来源已切换。');
  return captureSecFinancialSeries(namespace,entry,data,receipts,invoke,isCurrent,'annual');
 }
 return data;
}

/** A persisted TTL covers both supported series and every supplemental stage. */
export async function hasRecentSecFinancialCoverage(data:OrdinaryOverviewData,now:number){
 const profile=profileFor(data),kinds=profile.annualForm==='10-K'?['annual','independent_quarter'] as const:['annual'] as const;
 for(const kind of kinds){
  let complete=false;
  for(const fact of data.research?.facts??[]){
   if(fact.kind!=='original'||now<fact.fact.collected_ms||now-fact.fact.collected_ms>=86400000)continue;
   try{
    const bytes=Uint8Array.from(fact.fact.document);if(await hash(bytes)!==fact.fact.document_sha256)continue;
    const {archive}=await decodeSecArchive(bytes);
    if(profile.cik==='0001577552'&&!archive.issuer_inline)continue;
   if(archive.format!==(kind==='annual'?'sec-annual-concepts-v1':'sec-quarter-concepts-v1')||archive.cik!==profile.cik||!Array.isArray(archive.concepts)||archive.concepts.length>12)continue;
    const concepts:Record<string,string>={};for(const c of archive.concepts){const tag=c.url?.split('/').at(-1)?.replace(/\.json$/,'');if(typeof tag!=='string'||typeof c.body!=='string'||concepts[tag])throw Error();concepts[tag]=c.body;}
    const plans=await buildSecFinancialHistory(data,{submissions:archive.submissions.body,concepts,observedMs:fact.fact.collected_ms,...(archive.issuer_inline?{issuerInline:archive.issuer_inline}:{})},kind);
    if(plans.length&&plans.every(p=>data.cash?.snapshots.some(s=>sameDraft(s,p.cash))&&(!p.supplement||data.financial?.supplements.some(s=>cashCanonical(s.draft)===cashCanonical(p.supplement))))){complete=true;break;}
   }catch{/* An incomplete or unrelated archive cannot extend the TTL. */}
  }
  if(!complete)return false;
 }
 return true;
}

/** Annual history retains its original bytes and first observation when quarterly coverage is added. */
export async function captureSecFinancials(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,receipts:SecCaptureReceipts,invoke:SecInvoke,isCurrent=()=>true){
 const annual=await captureSecFinancialSeries(namespace,entry,data,receipts,invoke,isCurrent,'annual');
 if(profileFor(data).annualForm!=='10-K')return annual;
 return captureSecFinancialSeries(namespace,entry,annual,receipts,invoke,isCurrent,'independent_quarter');
}
