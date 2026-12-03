type RecordValue=Record<string,unknown>;
export type MeetingReturnMatch={fromMs:number;toMs:number;currency:string;scopeId:string};
const record=(value:unknown):RecordValue|null=>value!==null&&typeof value==="object"?value as RecordValue:null;
const text=(value:unknown)=>typeof value==="string"?value:null;
const number=(value:unknown)=>typeof value==="number"&&Number.isFinite(value)?value:null;

/** Exact frozen-return predicate shared by the meeting workflow's reuse paths. */
export function matchesMeetingReturn(value:unknown,match:MeetingReturnMatch){
 const frozen=record(value),report=record(frozen?.report),draft=record(report?.draft),query=record(draft?.query),summary=record(query?.summary),scope=record(summary?.fund_scope);
 const policy=text(summary?.valuation_policy);
 return number(query?.from_ms)===match.fromMs&&number(summary?.at_ms)===match.toMs&&text(summary?.currency)===match.currency&&text(scope?.id)===match.scopeId&&(policy==="fund_assets_v3"||policy==="fund_entitlements_v4"||policy==="fund_session_instant_v5");
}

/** A prior review is reusable only when it names this exact already-frozen return. */
export function matchingMeetingReviews(history:unknown[],returnId:string,match:MeetingReturnMatch){
 return history.filter(item=>{const review=record(item),sources=record(review?.sources),frozen=record(sources?.returns);return text(frozen?.id)===returnId&&matchesMeetingReturn(frozen,match)});
}
