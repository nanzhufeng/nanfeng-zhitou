import {sameValuationDraft as exact} from './valuationDraftReceipt';

type Scope={owner:string;catalog:string;entity:string};
type Snapshot<T>={input:T;candidate:Record<string,any>};
const id=(v:unknown)=>typeof v==='string'&&/^[0-9a-f]{32}$/.test(v);
const candidateKeys='id,scope,valuation_id,base_publication,thesis,financial_evidence,applicability,applicability_reason,model,currency,monetary_unit,share_unit,as_of_ms,forecast_start_ms,forecast_end_ms,created_ms,valid_until_ms,scenarios,per_share_scenarios,dcf,excess_cash,interest_bearing_debt,basic_shares,incremental_dilution,ideal_margin,attractive_margin,assumptions,risks,author,reason'.split(',').sort();

// Ordinary public research only. Private forms never receive this namespace.
// Persist an uncertain candidate before dispatch, not confirmation or a lease.
export function ordinaryValuationCheckpoint<T extends Record<string,unknown>>(namespace:string,scope:Scope,template:T){
 if(!namespace||namespace.length>128||namespace.includes('\0')||!Object.values(scope).every(id))throw Error('普通估值草稿范围无效。');
 const prefix=`nanfeng.ordinary-valuation-pending.v1:${encodeURIComponent(namespace)}:`;
 const key=prefix+[scope.owner,scope.catalog,scope.entity].join(':');
 let observed=window.localStorage.getItem(key);
 const valid=(snapshot:unknown)=>validateValuationSnapshot(snapshot,scope,template);

 function parse(raw:string|null):Snapshot<T>|null{
  if(raw===null)return null;
  if(raw.length>196608)throw Error('普通估值未决记录过大。');
  const record=JSON.parse(raw);
  if(!record||!exact(Object.keys(record).sort(),['namespace','revision','scope','snapshot','version'])||record.version!==1||record.namespace!==namespace||!id(record.revision)||!exact(record.scope,scope))throw Error('普通估值未决记录身份不匹配。');
  valid(record.snapshot);return record.snapshot;
 }
 const snapshot=parse(observed);
 function unchanged(){if(window.localStorage.getItem(key)!==observed)throw Error('另一页面已修改此估值未决记录，请重新读取；原候选未重发。');}
 return {snapshot,save(next:Snapshot<T>){
  valid(next);unchanged();
  if(observed===null){let count=0;for(let i=0;i<window.localStorage.length;i++)if(window.localStorage.key(i)?.startsWith(prefix))count++;if(count>=32)throw Error('普通估值未决记录已达上限，请先核对已有候选。');}
  const raw=JSON.stringify({version:1,namespace,scope,revision:crypto.randomUUID().replaceAll('-',''),snapshot:next});
  window.localStorage.setItem(key,raw);if(window.localStorage.getItem(key)!==raw)throw Error('普通估值未决记录未精确读回。');observed=raw;
 },clear(){unchanged();window.localStorage.removeItem(key);if(window.localStorage.getItem(key)!==null)throw Error('普通估值未决记录尚未清除，请重读核对。');observed=null;}};
}

export function validateValuationSnapshot<T extends Record<string,unknown>>(snapshot:any,scope:Scope,template:T):asserts snapshot is Snapshot<T>{
  const input=snapshot?.input,c=snapshot?.candidate;
  if(!snapshot||!exact(Object.keys(snapshot).sort(),['candidate','input'])||!input||!exact(Object.keys(input).sort(),Object.keys(template).sort()))throw Error('估值未决输入格式不匹配。');
  for(const [field,example] of Object.entries(template)){
   const value=input[field];
   if(Array.isArray(example)){
    if(!Array.isArray(value)||value.length>(field==='financialEvidenceIds'?128:3)||field!=='financialEvidenceIds'&&value.length!==3||value.some(v=>typeof v!=='string'||v.includes('\0')||v.length>32768))throw Error('估值情景输入无法核实。');
   }else if(typeof value!=='string'||value.includes('\0')||value.length>32768)throw Error('估值输入无法核实。');
  }
  if(!c||!exact(Object.keys(c).sort(),candidateKeys)||!id(c.id)||!id(c.valuation_id)||!exact(c.scope,scope)||!exact(c.author,{kind:'human',user_id:scope.owner})||!['price_earnings','equity_free_cash_flow_multiple','fcff_forward_multiple','fcff_dcf'].includes(c.model)||c.model!==input.model||c.reason!==input.reason.trim()||c.thesis?.id!==input.thesisId||c.base_publication!==(input.basePublication||null))throw Error('估值候选范围或原输入不匹配。');
  if(new TextEncoder().encode(JSON.stringify(snapshot)).length>196608)throw Error('估值未决输入超过保存范围。');
 }
