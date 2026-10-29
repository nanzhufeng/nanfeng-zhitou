import {validateDistribution,type DistributionInput} from './distributionFactorsRead';
export type PeriodCoverage={owner:string;scope_id:string;source_fingerprint:string;from_ms:number;to_ms:number;known_ms:number;declared_ms:number;complete_period_declared:boolean;source_refs:string[];evidence:string};
export type MixedEndpoint={native:string;units:string|null;nav:string|null;nav_observation:string|null;source_refs:string[];conversion:{request:{owner:string;base:string;quote:string;amount:string;at_ms:number;known_ms:number};native_amount:string;amount:string|null;rate:string|null;status:string;observation_ids:string[];context_ids:string[];issue:string|null}};
export type CapitalLeg={receipt_id:string;order_id:string;confirmation_id:string;cash_flow_id:string;fund_component_id:string;cash_component_id:string;at_ms:number;share_delta:string;confirmation_nav:string;native:string;settlement_fee?:string;receipt_source:string;conversion:MixedEndpoint["conversion"]};
export type ReinvestmentLeg={order_id:string;confirmation_id:string;distribution_ref:string;fund_component_id:string;at_ms:number;reinvestment_at_ms?:number;fee_conversion?:MixedEndpoint["conversion"];tax_conversion?:MixedEndpoint["conversion"];share_delta:string;confirmation_nav:string;native:string;fee:string;tax:string;confirmation_source:string;conversion:MixedEndpoint["conversion"]};
export type MixedFactors={version:string;frozen_id:string;from_ms:number;to_ms:number;known_ms:number;currency:string;source_fingerprint:string;opening_source_fingerprint:string;closing_source_fingerprint:string;opening_prefix:string;closing_prefix:string;coverage_status:string;coverage:PeriodCoverage|null;items:{id:string;account:string;catalog:string|null;fund:string|null;native_currency:string;opening:MixedEndpoint;closing:MixedEndpoint;capital_legs?:CapitalLeg[];reinvestment_legs?:ReinvestmentLeg[];distribution?:DistributionInput;dividend?:string|null;fee?:string|null;tax?:string|null;nav_change:string|null;fx_change:string|null;total:string|null}[];dividend?:string|null;fee?:string|null;tax?:string|null;nav_change:string|null;fx_change:string|null;total:string|null;issue:string|null};
type Side={fingerprint:string;cursor:unknown;rows:{account:string;currency:string;cash:string|null;converted_cash:MixedEndpoint["conversion"]|null}[];fund_portfolio?:{scope:{id:string;owner:string};rows:{group:{id:string;account:string;catalog:string;fund:string};sources:string[];value:string|null;confirmed_shares:string|null;currency:string|null;nav:{state:string;nav?:string;observation_id?:string};converted:MixedEndpoint["conversion"]|null}[]}};
type FrozenFlow={id:string;owner:string;account:string;currency:string;amount:string;converted:string|null;at_ms:number;source:string;fixed_external:boolean|null;proof:string|null};
type BoundSource={id:string;owner?:string;period_coverage?:PeriodCoverage;report:{draft:{query:{from_ms:number;summary:{currency:string;at_ms:number;known_ms:number}}};sources:{fingerprint:string;opening:Side;closing:Side;flows?:FrozenFlow[]};result:{money_pnl:string|null}}};
type Receipt={recorded_ms:number;cash_record:{recorded_ms:string;event:{id:string;action:{kind:string;fact:{amount:string;currency:string;effective_ms:string;order:number;order_domain:string}}}};preview:{id:string;owner:string;prepared_ms:number;context:{owner:string;account:string;currency:string};order:{id:string;owner:string;account:string;catalog:string;fund:string;currency:string;kind:string;reverses:string|null;source_fingerprint:string};confirmation:{id:string;order_id:string;confirmed_shares:string;confirmed_value:string;confirmed_nav:string;confirmation_date_ms:number;nav_date_ms:number;evidence_fingerprint:string};file:{owner:string;order_id:string;received_ms:number;raw_sha256:string;wire:{order_id:string;confirmation_id:string;order_source_fingerprint:string;confirmation_evidence_fingerprint:string;currency:string;settlement_ms:number;actual_amount:string;fee_amount:string;split?:unknown;merge?:unknown}};amounts:{actual_amount:string;confirmed_amount:string;cash_amount:string;fee_amount:string;unexplained_difference:string;difference_from_confirmation:string;settlement_ms:number;confirmation_ms:number}}};
export function coverageSourceRefs(s:{opening:{fingerprint:string;fund_portfolio?:{rows:{sources:string[]}[]}};closing:{fingerprint:string;fund_portfolio?:{rows:{sources:string[]}[]}}}):string[]{
 return [...new Set([s.opening.fingerprint,s.closing.fingerprint,...[s.opening,s.closing].flatMap(v=>v.fund_portfolio?.rows.flatMap(r=>r.sources)??[])])].sort();
}
const decimal=(v:unknown)=>typeof v==="string"&&/^-?\d+(\.\d+)?$/.test(v);
export function distributionCoverageRefs(report:MixedFactors,s:Parameters<typeof coverageSourceRefs>[0]):string[]{
 return [...new Set([...coverageSourceRefs(s),...report.items.flatMap(i=>i.distribution?.originals.flatMap(o=>[`distribution-original:${o.publication.original_id}:${o.publication.original_sha256}`,`distribution-publication:${o.publication.receipt_id}`])??[])])].sort();
}
export type Exact={n:bigint;d:bigint};
export function exact(v:unknown):Exact {if(!decimal(v)||String(v).length>96)throw new Error("因子金额无效");const [whole,frac=""]=String(v).split(".");return {n:BigInt(whole+frac),d:10n**BigInt(frac.length)};}
export const add=(a:Exact,b:Exact):Exact=>({n:a.n*b.d+b.n*a.d,d:a.d*b.d});
export const neg=(a:Exact):Exact=>({n:-a.n,d:a.d});
export const mul=(a:Exact,b:Exact):Exact=>({n:a.n*b.n,d:a.d*b.d});
export const equal=(a:Exact,b:Exact)=>a.n*b.d===b.n*a.d;
export function exactText(v:Exact):string{const digits=v.d.toString().length-1;if(10n**BigInt(digits)!==v.d)throw Error('非十进制金额');const sign=v.n<0n?'-':'',raw=(v.n<0n?-v.n:v.n).toString().padStart(digits+1,'0');return sign+(digits?`${raw.slice(0,-digits)}.${raw.slice(-digits)}`.replace(/\.?0+$/,''):raw);}
export function same(a:unknown,b:unknown):boolean{
 if(a===b)return true;if(!a||!b||typeof a!=="object"||typeof b!=="object")return false;
 if(Array.isArray(a)||Array.isArray(b))return Array.isArray(a)&&Array.isArray(b)&&a.length===b.length&&a.every((v,i)=>same(v,b[i]));
 const x=a as Record<string,unknown>,y=b as Record<string,unknown>;const keys=Object.keys(x).sort();return same(keys,Object.keys(y).sort())&&keys.every(k=>same(x[k],y[k]));
}
function prefixMatches(raw:string,cursor:unknown):boolean {try {const parsed=JSON.parse(raw);return raw===JSON.stringify(parsed)&&same(parsed,cursor);}catch{return false;}}
type ReinvestmentSource={candidate:{id:string;prepared_ms:number;draft:{statement_id:string;kind:string;currency:string;distribution_ref:string;order_ms:number};order:{id:string;owner:string;account:string;catalog:string;fund:string;currency:string;kind:string;order_date_ms:number;reverses:string|null;profile_id:string;source_fingerprint:string};anchor:ReinvestmentAnchor};confirmed:{kind:string;recorded_ms:number;order_end:number;confirmation_end:number;preview:{id:string;prepared_ms:number;anchor:ReinvestmentAnchor;confirmation:{id:string;order_id:string;reviewer:string;confirmed_shares:string;confirmed_nav:string;confirmed_value:string;confirmation_date_ms:number;nav_date_ms:number;disclosure_date_ms:number;evidence_fingerprint:string};file:{id:string;owner:string;order_id:string;raw:number[];raw_sha256:string;local_use_declared:boolean;received_ms:number;issues:string[];wire:{order_id:string;distribution_ref:string;shares:string;value:string;nav:string;confirmation_ms:number;nav_ms:number;disclosure_ms:number;status:string;distribution_rights:{distribution_ref:string;currency:string;amount:string;effective_ms:number;fee:string;tax:string;source:string}}};projection:{state:string;projection:{owner:string;account:string;catalog:string;fund:string;as_of_ms:number;confirmed_nav:string;nav_date_ms:number}}}}};
type ReinvestmentAnchor={order_end:number;confirmation_end:number;statement_end:number;fingerprint:string;statement:{id:string;owner:string;account:string;catalog:string;fund:string;currency:string;profile_id:string;recorded_ms:number};profile:{id:string;account_reference:string}};
export async function validateReinvestmentSource(leg:ReinvestmentLeg,item:MixedFactors["items"][number],coverage:PeriodCoverage,cursor:unknown,fail:()=>void,independent=false):Promise<void>{
 let src:ReinvestmentSource;try{src=JSON.parse(leg.confirmation_source);}catch{fail();throw new Error("再投原件无效");}
 const candidate=src.candidate,fact=src.confirmed,p=fact.preview,o=candidate.order,d=candidate.draft,file=p.file,w=file.wire,r=w.distribution_rights,confirmation=p.confirmation;
 const confirmedAt=leg.reinvestment_at_ms??leg.at_ms;
 const costTimes=r as typeof r&{fee_effective_ms?:number;tax_effective_ms?:number};
 for(const [amount,conversion,at] of [[leg.fee,leg.fee_conversion,costTimes.fee_effective_ms],[leg.tax,leg.tax_conversion,costTimes.tax_effective_ms]] as const){
  if(independent)continue;
  if(leg.reinvestment_at_ms===undefined||exact(amount).n===0n){if(conversion!==undefined)fail();continue;}
  if(!Number.isSafeInteger(at)||at!<leg.at_ms||at!>confirmedAt||!conversion||conversion.request.at_ms!==at)fail();
 }
 const prefix=(cursor as {funds?:{orders:number;confirmations:number;statements:number;publications:number}}).funds;
 if(!prefix||prefix.publications<=0||fact.kind!=="confirmed"||!candidate.id||!p.id||file.id!==confirmation.id||!o.source_fingerprint||fact.recorded_ms>coverage.known_ms||fact.recorded_ms<p.prepared_ms
  ||candidate.prepared_ms>file.received_ms||file.received_ms>p.prepared_ms||p.prepared_ms>coverage.known_ms||fact.order_end<0||fact.order_end>prefix.orders||fact.confirmation_end<0||fact.confirmation_end>prefix.confirmations
  ||o.id!==leg.order_id||o.owner!==coverage.owner||o.account!==item.account||o.catalog!==item.catalog||o.fund!==item.fund||o.currency!==item.native_currency||o.kind!=="reinvest_dividend"||o.reverses!=null||o.order_date_ms!==confirmedAt
  ||d.kind!==o.kind||d.currency!==o.currency||d.distribution_ref!==leg.distribution_ref||d.order_ms!==confirmedAt||!file.local_use_declared||file.issues.length!==0||file.owner!==coverage.owner||file.order_id!==o.id
  ||confirmation.id!==leg.confirmation_id||confirmation.order_id!==o.id||confirmation.reviewer!==coverage.owner||confirmation.evidence_fingerprint!==file.raw_sha256
  ||confirmation.confirmation_date_ms!==confirmedAt||confirmation.nav_date_ms!==confirmedAt||confirmation.disclosure_date_ms!==w.disclosure_ms||w.disclosure_ms>file.received_ms||w.disclosure_ms>coverage.known_ms
  ||w.order_id!==o.id||w.status!=="confirmed"||w.confirmation_ms!==confirmedAt||w.nav_ms!==confirmedAt||w.distribution_ref!==leg.distribution_ref||r.distribution_ref!==leg.distribution_ref||r.currency!==item.native_currency||r.effective_ms!==leg.at_ms
  ||!r.source.trim()||r.source.length>2048||/[\u0000-\u001f\u007f]/.test(r.source)
  ||!equal(exact(r.amount),exact(leg.native))||!equal(exact(r.fee),exact(leg.fee))||!equal(exact(r.tax),exact(leg.tax))
  ||[w.value,confirmation.confirmed_value].some(v=>!equal(exact(v),add(add(exact(leg.native),neg(exact(leg.fee))),neg(exact(leg.tax)))))
  ||[w.shares,confirmation.confirmed_shares].some(v=>!equal(exact(v),exact(leg.share_delta)))||[w.nav,confirmation.confirmed_nav].some(v=>!equal(exact(v),exact(leg.confirmation_nav))))fail();
 for(const anchor of [candidate.anchor,p.anchor]){
  const s=anchor.statement;
  if(!anchor.fingerprint||anchor.order_end<0||anchor.order_end>prefix!.orders||anchor.confirmation_end<0||anchor.confirmation_end>prefix!.confirmations||anchor.statement_end<0||anchor.statement_end>prefix!.statements
   ||s.id!==d.statement_id||!item.closing.source_refs.includes(s.id)||s.owner!==coverage.owner||s.account!==item.account||s.catalog!==item.catalog||s.fund!==item.fund||s.currency!==item.native_currency||s.recorded_ms>coverage.known_ms
   ||s.profile_id!==o.profile_id||anchor.profile.id!==o.profile_id||anchor.profile.account_reference!==item.account)fail();
 }
 const projected=p.projection.projection;
 if(p.projection.state!=="ready"||projected.owner!==coverage.owner||projected.account!==item.account||projected.catalog!==item.catalog||projected.fund!==item.fund||projected.as_of_ms!==p.prepared_ms||projected.nav_date_ms!==confirmedAt||!equal(exact(projected.confirmed_nav),exact(leg.confirmation_nav)))fail();
 if(!Array.isArray(file.raw)||file.raw.length===0||file.raw.some(v=>!Number.isInteger(v)||v<0||v>255))fail();
 const raw=new Uint8Array(file.raw);let wire:unknown;try{wire=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(raw));}catch{fail();}
 const digest=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",raw)),v=>v.toString(16).padStart(2,"0")).join("");
 if(!same(wire,w)||digest!==file.raw_sha256)fail();
}
export async function validateMixedFactors(report:MixedFactors,source:unknown,total:unknown):Promise<void> {
 return validateFactorScope(report,source,total,false);
}
export async function validateGeneralFundFactors(report:MixedFactors,source:unknown,total:unknown):Promise<void> {
 return validateFactorScope(report,source,total,true);
}
async function validateFactorScope(report:MixedFactors,source:unknown,total:unknown,component:boolean):Promise<void> {
 const f=source as BoundSource,q=f.report.draft.query,s=f.report.sources;
 const fail=()=>{throw new Error("基金现金因子与所选冻结的身份、期间或完整来源不一致");};
 const independentComponent=component&&report.version==='frozen-general-fund-component-factors-v4-independent-entitlements';
 const independent=independentComponent||['frozen-fund-cash-factors-v6','frozen-fund-cash-factors-v7'].includes(report.version),eventVersion=report.version==='frozen-fund-cash-factors-v7';
 const capitalFees=component&&(independentComponent||report.version==='frozen-general-fund-component-factors-v3-settlement-fees');
 if(!s||!(component?(capitalFees||report.version==='frozen-general-fund-component-factors-v2'):["frozen-fund-cash-factors-v1","frozen-fund-cash-factors-v2","frozen-fund-cash-factors-v3","frozen-fund-cash-factors-v4","frozen-fund-cash-factors-v5","frozen-fund-cash-factors-v6","frozen-fund-cash-factors-v7"].includes(report.version))||report.frozen_id!==f.id||report.from_ms!==q.from_ms||report.to_ms!==q.summary.at_ms||report.known_ms!==q.summary.known_ms||report.currency!==q.summary.currency
   ||report.source_fingerprint!==s.fingerprint||report.opening_source_fingerprint!==s.opening.fingerprint||report.closing_source_fingerprint!==s.closing.fingerprint
   ||!prefixMatches(report.opening_prefix,s.opening.cursor)||!prefixMatches(report.closing_prefix,s.closing.cursor)||!Array.isArray(report.items)||!same(report.coverage,f.period_coverage??null))fail();
 if(report.issue){if([report.nav_change,report.fx_change,report.total,report.dividend,report.fee,report.tax].some(v=>v!=null)||report.items.some(i=>[i.nav_change,i.fx_change,i.total,i.dividend,i.fee,i.tax].some(v=>v!=null)))fail();return;}
 const c=report.coverage,scope=s.closing.fund_portfolio?.scope;
 if(!c||!scope||c.owner!==f.owner||c.owner!==scope.owner||c.scope_id!==scope.id||c.source_fingerprint!==s.fingerprint||c.from_ms!==q.from_ms||c.to_ms!==q.summary.at_ms||c.known_ms!==q.summary.known_ms
   ||!c.complete_period_declared||!c.evidence.trim()||!same(c.source_refs,independent?distributionCoverageRefs(report,s):coverageSourceRefs(s))||report.coverage_status!=="human_declared_complete_period"
   ||[report.nav_change,report.fx_change,report.total].some(v=>!decimal(v))||report.total!==total||(!component&&report.total!==f.report.result.money_pnl))fail();
 const ids=new Set<string>();
 const hasCapital=report.items.some(i=>(i.capital_legs?.length??0)>0);
 const hasReinvestment=independent||report.items.some(i=>(i.reinvestment_legs?.length??0)>0);
 const hasCosts=independent||report.items.some(i=>(i.reinvestment_legs??[]).some(l=>!equal(exact(l.fee),exact("0"))||!equal(exact(l.tax),exact("0"))));
 const hasSettlementFees=report.items.some(i=>(i.capital_legs??[]).some(l=>l.settlement_fee!==undefined));
 if(!independentComponent&&capitalFees!==hasSettlementFees)fail();
 const hasCrossDate=report.items.some(i=>(i.reinvestment_legs??[]).some(l=>l.reinvestment_at_ms!==undefined));
 if(component?(independentComponent?!report.items.some(i=>!!i.distribution):(!hasCapital||hasReinvestment||hasCosts||hasCrossDate)):report.version!==(independent?(eventVersion?"frozen-fund-cash-factors-v7":"frozen-fund-cash-factors-v6"):hasCrossDate?"frozen-fund-cash-factors-v5":hasCosts?"frozen-fund-cash-factors-v4":hasReinvestment?"frozen-fund-cash-factors-v3":hasCapital?"frozen-fund-cash-factors-v2":"frozen-fund-cash-factors-v1"))fail();
 if(hasReinvestment?!decimal(report.dividend):report.dividend!==undefined)fail();
 if((hasCosts||capitalFees)?(!decimal(report.fee)||!decimal(report.tax)):(report.fee!==undefined||report.tax!==undefined))fail();
 const distributions=new Set<string>(),confirmations=new Set<string>();
 const pairs=new Map<string,{item:MixedFactors["items"][number];leg:CapitalLeg}[]>(),usedFlows=new Set<string>();
 let navSum=exact("0"),fxSum=exact("0"),totalSum=exact("0"),dividendSum=exact("0"),feeSum=exact("0"),taxSum=exact("0");
 if(report.items.length!==s.opening.rows.length+(s.opening.fund_portfolio?.rows.length??0))fail();
 for(const i of report.items){
  const proofOnly=component&&!i.fund;
  if(!i.id||ids.has(i.id)||(proofOnly?[i.nav_change,i.fx_change,i.total].some(v=>v!==null):[i.nav_change,i.fx_change,i.total].some(v=>!decimal(v))))fail();ids.add(i.id);
  const ra=exact(i.native_currency===report.currency?"1":i.opening.conversion.rate),rb=exact(i.native_currency===report.currency?"1":i.closing.conversion.rate);
  const a=exact(i.opening.native),b=exact(i.closing.native),nav=exact(proofOnly?'0':i.nav_change),fx=exact(proofOnly?'0':i.fx_change),sum=exact(proofOnly?'0':i.total);
  let principal=exact("0"),flowFx=exact("0"),shares=exact("0"),rights=exact("0"),dividend=exact("0"),fee=exact("0"),tax=exact("0"),pa=exact("0"),pb=exact("0");const receipts=new Set<string>();
  if(i.capital_legs!==undefined&&!Array.isArray(i.capital_legs))fail();
  for(const leg of i.capital_legs??[]){
   if(!leg.receipt_id||receipts.has(leg.receipt_id)||i.id!==(i.fund?leg.fund_component_id:leg.cash_component_id)||leg.at_ms<=q.from_ms||leg.at_ms>q.summary.at_ms)fail();receipts.add(leg.receipt_id);
   const entries=pairs.get(leg.receipt_id)??[];entries.push({item:i,leg});pairs.set(leg.receipt_id,entries);
   const p=exact(leg.native),rate=exact(i.native_currency===report.currency?"1":leg.conversion.rate),cv=leg.conversion;
   if(cv.request.owner!==c!.owner||cv.request.base!==i.native_currency||cv.request.quote!==report.currency||cv.request.at_ms!==leg.at_ms||cv.request.known_ms!==report.known_ms||cv.request.amount!==leg.native||cv.native_amount!==leg.native||cv.issue||rate.n<=0n||!equal(exact(cv.amount),mul(p,rate)))fail();
   if(i.native_currency===report.currency?(cv.status!=="native_currency"||cv.rate!==null||cv.observation_ids.length!==0||cv.context_ids.length!==0):(cv.status!=="direct"||cv.observation_ids.length!==1||cv.context_ids.length!==1))fail();
   let receipt:Receipt;try{receipt=JSON.parse(leg.receipt_source);}catch{fail();throw new Error("到账来源无效");}
   const v=receipt.preview,o=v.order,confirmation=v.confirmation,amounts=v.amounts,w=v.file.wire,event=receipt.cash_record.event,fact=event.action.fact;
   const flow=s.flows?.find(x=>x.id===leg.cash_flow_id);let cashRecord:unknown;try{cashRecord=JSON.parse(flow?.source??"");}catch{fail();}
   const rawFile=v.file as typeof v.file&{raw:number[]},rawEvent=event as typeof event&{evidence:{raw:number[]}};
   let rawWire:unknown;try{rawWire=JSON.parse(new TextDecoder().decode(new Uint8Array(rawFile.raw)));}catch{fail();}
   if(!Array.isArray(rawFile.raw)||!same(rawFile.raw,rawEvent.evidence.raw)||!same(rawWire,w))fail();
   const fund=report.items.find(x=>x.id===leg.fund_component_id&&!!x.fund),cash=report.items.find(x=>x.id===leg.cash_component_id&&!x.fund);
   if(!flow||!fund||!cash||!same(cashRecord,receipt.cash_record)||flow.proof!==`fund-settlement:${leg.receipt_id}`||flow.fixed_external!==false||flow.owner!==c!.owner||flow.account!==cash.account||flow.currency!==i.native_currency||flow.at_ms!==leg.at_ms
    ||v.id!==leg.receipt_id||o.id!==leg.order_id||confirmation.id!==leg.confirmation_id||confirmation.order_id!==o.id||event.id!==leg.cash_flow_id||event.action.kind!=="Record"
    ||v.owner!==c!.owner||o.owner!==c!.owner||v.context.owner!==c!.owner||v.file.owner!==c!.owner||v.context.account!==cash.account||v.context.currency!==i.native_currency||o.currency!==i.native_currency||fact.currency!==i.native_currency
    ||o.account!==fund.account||o.catalog!==fund.catalog||o.fund!==fund.fund||o.reverses!=null||!["subscribe","redeem"].includes(o.kind)||receipt.recorded_ms>q.summary.known_ms||Number(receipt.cash_record.recorded_ms)>q.summary.known_ms||v.prepared_ms>q.summary.known_ms||v.file.received_ms>q.summary.known_ms
    ||confirmation.confirmation_date_ms!==leg.at_ms||confirmation.nav_date_ms!==leg.at_ms||Number(fact.effective_ms)!==leg.at_ms||amounts.settlement_ms!==leg.at_ms||amounts.confirmation_ms!==leg.at_ms
    ||w.order_id!==o.id||v.file.order_id!==o.id||w.confirmation_id!==confirmation.id||w.order_source_fingerprint!==o.source_fingerprint||w.confirmation_evidence_fingerprint!==confirmation.evidence_fingerprint||w.currency!==i.native_currency||w.settlement_ms!==leg.at_ms||w.split!=null||w.merge!=null)fail();
   const units=exact(confirmation.confirmed_shares),confirmed=exact(confirmation.confirmed_value),cn=exact(confirmation.confirmed_nav),signed=o.kind==="subscribe"?confirmed:neg(confirmed);
   const cost=exact(leg.settlement_fee??'0'),boundary=add(signed,cost),actual=o.kind==='subscribe'?boundary:neg(boundary);
   if((!capitalFees&&leg.settlement_fee!==undefined)||(leg.settlement_fee!==undefined&&(!decimal(leg.settlement_fee)||cost.n<=0n)))fail();
   if(units.n<=0n||cn.n<=0n||!equal(mul(units,cn),confirmed)||!equal(exact(leg.confirmation_nav),cn)||!equal(exact(leg.share_delta),o.kind==="subscribe"?units:neg(units))
    ||!equal(p,i.fund?boundary:neg(boundary))||!equal(exact(flow!.amount),neg(boundary))||!equal(exact(fact.amount),neg(boundary))||!equal(exact(amounts.cash_amount),neg(boundary))
    ||!equal(exact(amounts.confirmed_amount),confirmed)||[amounts.actual_amount,w.actual_amount].some(x=>!equal(exact(x),actual))||[amounts.fee_amount,w.fee_amount].some(x=>!equal(exact(x),cost))||!equal(exact(amounts.unexplained_difference),exact('0'))||!equal(exact(amounts.difference_from_confirmation),o.kind==='subscribe'?cost:neg(cost)))fail();
   if(!i.fund){if(usedFlows.has(flow!.id)||!equal(exact(flow!.converted),exact(cv.amount)))fail();usedFlows.add(flow!.id);}
   const economic=i.fund?signed:p;
   principal=add(principal,economic);flowFx=add(flowFx,mul(economic,add(rb,neg(rate))));shares=add(shares,exact(leg.share_delta));
   if(i.fund)fee=add(fee,neg(mul(cost,rate)));
  }
  if(independent&&i.fund){
   if(!i.distribution||(i.reinvestment_legs?.length??0)>0)fail();
   const split=await validateDistribution(i,report,s.opening.cursor,s.closing.cursor);
   pa=split.opening;pb=split.closing;rights=split.consumed;shares=add(shares,split.shares);dividend=split.dividend;fee=independentComponent?add(fee,split.fee):split.fee;tax=split.tax;flowFx=add(flowFx,split.carry);
   for(const side of ['opening','closing'] as const){const row=s[side].fund_portfolio?.rows.find(r=>`fund:${r.group.id}`===i.id) as {pending_distribution?:{amount:string}}|undefined;if(!row?.pending_distribution||!equal(exact(row.pending_distribution.amount),side==='opening'?pa:pb))fail();}
  }else if(i.distribution!==undefined)fail();
  if(i.reinvestment_legs!==undefined&&!Array.isArray(i.reinvestment_legs))fail();
  for(const leg of i.reinvestment_legs??[]){
   const key=JSON.stringify([i.account,i.catalog,i.fund,leg.distribution_ref]);
   if(leg.reinvestment_at_ms!==undefined&&(!Number.isSafeInteger(leg.reinvestment_at_ms)||leg.reinvestment_at_ms<=leg.at_ms||leg.reinvestment_at_ms>q.summary.at_ms))fail();
   if(!i.fund||leg.fund_component_id!==i.id||!leg.distribution_ref||!leg.confirmation_id||distributions.has(key)||confirmations.has(leg.confirmation_id)||leg.at_ms<=q.from_ms||leg.at_ms>q.summary.at_ms)fail();
   distributions.add(key);confirmations.add(leg.confirmation_id);
   const amount=exact(leg.native),units=exact(leg.share_delta),cn=exact(leg.confirmation_nav),cv=leg.conversion,rate=exact(i.native_currency===report.currency?"1":cv.rate);
   const lf=exact(leg.fee),lt=exact(leg.tax),net=add(add(amount,neg(lf)),neg(lt));
   if(amount.n<=0n||units.n<=0n||cn.n<=0n||lf.n<0n||lt.n<0n||net.n<=0n||!equal(mul(units,cn),net)||cv.issue||rate.n<=0n
    ||cv.request.owner!==c!.owner||cv.request.base!==i.native_currency||cv.request.quote!==report.currency||cv.request.at_ms!==leg.at_ms||cv.request.known_ms!==report.known_ms||cv.request.amount!==leg.native||cv.native_amount!==leg.native||!equal(exact(cv.amount),mul(amount,rate)))fail();
   if(i.native_currency===report.currency?(cv.status!=="native_currency"||cv.rate!==null||cv.observation_ids.length!==0||cv.context_ids.length!==0):(cv.status!=="direct"||cv.observation_ids.length!==1||cv.context_ids.length!==1))fail();
   await validateReinvestmentSource(leg,i,c!,s.closing.cursor,fail);
   const costRate=(amount:string,conversion:ReinvestmentLeg["fee_conversion"])=>{
    if(leg.reinvestment_at_ms===undefined||exact(amount).n===0n){if(conversion!==undefined)fail();return rate;}
    if(!conversion)fail();const v=conversion!,cr=exact(i.native_currency===report.currency?"1":v.rate);
    if(v.request.owner!==c!.owner||v.request.base!==i.native_currency||v.request.quote!==report.currency||v.request.known_ms!==report.known_ms||v.request.amount!==amount||v.native_amount!==amount||v.issue||cr.n<=0n||!equal(exact(v.amount),mul(exact(amount),cr)))fail();
    if(i.native_currency===report.currency?(v.status!=="native_currency"||v.rate!==null||v.observation_ids.length!==0||v.context_ids.length!==0):(v.status!=="direct"||v.observation_ids.length!==1||v.context_ids.length!==1||!v.observation_ids[0]||!v.context_ids[0]))fail();
    return cr;
   };
   const fr=costRate(leg.fee,leg.fee_conversion),tr=costRate(leg.tax,leg.tax_conversion);
   rights=add(rights,net);shares=add(shares,units);dividend=add(dividend,mul(amount,rate));fee=add(fee,neg(mul(lf,fr)));tax=add(tax,neg(mul(lt,tr)));flowFx=add(flowFx,add(add(mul(net,add(rb,neg(rate))),mul(lf,add(fr,neg(rate)))),mul(lt,add(tr,neg(rate)))));
  }
  if(proofOnly?((i.dividend!=null||i.distribution!==undefined||(i.reinvestment_legs?.length??0)>0)||dividend.n!==0n):hasReinvestment?!equal(exact(i.dividend),dividend):i.dividend!==undefined)fail();
  if(proofOnly?((i.fee!=null||i.tax!=null)||fee.n!==0n||tax.n!==0n):(hasCosts||capitalFees)?(!equal(exact(i.fee),fee)||!equal(exact(i.tax),tax)):(i.fee!==undefined||i.tax!==undefined))fail();
  if(i.fund){if(!equal(exact(i.closing.units),add(exact(i.opening.units),shares)))fail();}else if(!proofOnly&&!equal(b,add(a,principal)))fail();
  if((!proofOnly&&(!equal(nav,mul(add(add(add(add(add(b,neg(pb)),neg(a)),pa),neg(principal)),neg(rights)),rb))||!equal(fx,add(mul(a,add(rb,neg(ra))),flowFx))||!equal(sum,add(add(add(add(nav,fx),dividend),fee),tax))))
    ||!equal(exact(i.opening.conversion.amount),mul(a,ra))||!equal(exact(i.closing.conversion.amount),mul(b,rb)))fail();
  navSum=add(navSum,nav);fxSum=add(fxSum,fx);totalSum=add(totalSum,sum);dividendSum=add(dividendSum,dividend);feeSum=add(feeSum,fee);taxSum=add(taxSum,tax);
  for(const [side,at] of [["opening",q.from_ms],["closing",q.summary.at_ms]] as const){
   const e=i[side],v=s[side],fund=v.fund_portfolio?.rows.find(r=>`fund:${r.group.id}`===i.id),cash=v.rows.find(r=>`account:${r.account}`===i.id),fx=e.conversion;
   if(!fx||fx.request.owner!==c!.owner||fx.request.at_ms!==at||fx.request.known_ms!==q.summary.known_ms||fx.request.base!==i.native_currency||fx.request.quote!==q.summary.currency||fx.request.amount!==e.native||fx.native_amount!==e.native||fx.issue||!decimal(fx.amount))fail();
   if(i.fund){if(!fund||fund.group.account!==i.account||fund.group.catalog!==i.catalog||fund.group.fund!==i.fund||fund.currency!==i.native_currency||fund.value!==e.native||fund.confirmed_shares!==e.units||fund.nav.nav!==e.nav||fund.nav.observation_id!==e.nav_observation||!same(fund.sources,e.source_refs)||!same(fund.converted,fx))fail();}
   else if(!cash||i.catalog!==null||cash.account!==i.account||cash.currency!==i.native_currency||cash.cash!==e.native||e.units!==null||e.nav!==null||e.nav_observation!==null||!same(e.source_refs,[v.fingerprint])||!same(cash.converted_cash,fx))fail();
  }
 }
 for(const pair of pairs.values()){
  if(pair.length!==2)fail();const fund=pair.find(x=>!!x.item.fund),cash=pair.find(x=>!x.item.fund);if(!fund||!cash)fail();
  const a=fund!.leg,b=cash!.leg;
  if(fund!.item.native_currency!==cash!.item.native_currency||["order_id","confirmation_id","cash_flow_id","fund_component_id","cash_component_id","at_ms","share_delta","confirmation_nav","receipt_source","settlement_fee"].some(k=>a[k as keyof CapitalLeg]!==b[k as keyof CapitalLeg])||!equal(add(exact(a.native),exact(b.native)),exact("0"))||!equal(add(exact(a.conversion.amount),exact(b.conversion.amount)),exact("0")))fail();
 }
 if(usedFlows.size!==(component?s.flows?.filter(x=>x.proof?.startsWith('fund-settlement:')).length:s.flows?.length??0))fail();
 if(!equal(navSum,exact(report.nav_change))||!equal(fxSum,exact(report.fx_change))||!equal(totalSum,exact(report.total))||!equal(add(add(add(add(navSum,fxSum),dividendSum),feeSum),taxSum),totalSum)||(hasReinvestment&&!equal(dividendSum,exact(report.dividend)))||((hasCosts||capitalFees)&&(!equal(feeSum,exact(report.fee))||!equal(taxSum,exact(report.tax)))))fail();
}
