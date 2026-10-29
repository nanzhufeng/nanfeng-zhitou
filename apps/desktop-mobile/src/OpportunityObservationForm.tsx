import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {useEffect,useState,useRef} from "react";
import {useJournalDraft} from "./JournalDraftState";
import {WorkspaceFormActions} from "./WorkspaceFormActions";
import "./opportunity-form.css";
import {sameValuationDraft} from "./valuationDraftReceipt";

type RecordValue=Record<string,any>;
type Scope={owner:string;catalog:string;entity:string};
type Draft={observedAt?:string;publicationId:string;price:string;evidenceId:string;thesisHealth:string;evidenceQuality:string;financials:string;cooldown:string;orderBudget:string;reserve:string;liquidity:string;positionLimit:string;concentrationLimit:string;validUntil:string;reason:string};
const utc=(ms:number)=>new Date(ms).toISOString().slice(0,16);
const empty=():Draft=>({observedAt:utc(Date.now()),publicationId:"",price:"",evidenceId:"",thesisHealth:"unknown",evidenceQuality:"unknown",financials:"unknown",cooldown:"unknown",orderBudget:"",reserve:"",liquidity:"",positionLimit:"",concentrationLimit:"",validUntil:utc(Date.now()+3600000),reason:""});
const number=(value:string,label:string)=>{const v=value.trim();if(!v)return null;if(!/^\d+(?:\.\d+)?$/.test(v))throw Error(`${label}须为非负十进制数`);return v};
const decision=(value:string)=>value==="yes"?true:value==="no"?false:null;
const id=()=>crypto.randomUUID().replaceAll("-","");
async function fingerprint(value:RecordValue){const receipt=value.reference_fingerprint;if(typeof receipt!=="string"||! /^[0-9a-f]{64}$/.test(receipt))throw Error("正式估值或价格证据的领域指纹回执缺失，请重新读取来源");return receipt}

export async function createOpportunityObservation(draft:Draft,scope:Scope,publications:RecordValue[],research:{kind:string;fact:RecordValue}[],source:RecordValue|null,now=Date.now(),storageKind:"identity"|"ordinary"="identity"){
 const publication=publications.find(item=>item.id===draft.publicationId);
 if(!publication?.frozen_candidate||publication.frozen_candidate.scope?.owner!==scope.owner||publication.frozen_candidate.scope?.catalog!==scope.catalog||publication.frozen_candidate.scope?.entity!==scope.entity)throw Error("请选择当前证券的正式估值版本");
 const observed=storageKind==="ordinary"?Date.parse(`${draft.observedAt}Z`):Number(source?.as_of_ms),validUntil=Date.parse(`${draft.validUntil}Z`);
 if(!Number.isSafeInteger(observed)||observed<=0||observed>now||!Number.isFinite(validUntil)||validUntil<=now)throw Error("观察时点或观察有效期无效");
 const price=number(draft.price,"观察价格"),budget=number(draft.orderBudget,"含费税订单预算"),reserve=number(draft.reserve,"最低现金保留"),liquidity=number(draft.liquidity,"可执行流动性"),positionLimit=number(draft.positionLimit,"仓位上限"),concentrationLimit=number(draft.concentrationLimit,"集中度上限");
 if(price!==null&&Number(price)<=0)throw Error("观察价格须大于零");
 for(const [label,value] of [["仓位上限",positionLimit],["集中度上限",concentrationLimit]] as const)if(value!==null&&Number(value)>1)throw Error(`${label}须在 0 到 1 之间`);
 const evidence=price===null?null:research.find(item=>item.kind==="evidence"&&item.fact.id===draft.evidenceId&&item.fact.kind==="public_fact")?.fact;
 if(price!==null&&(!evidence||evidence.scope?.owner!==scope.owner||evidence.scope?.catalog!==scope.catalog||evidence.scope?.entity!==scope.entity||!Number.isSafeInteger(Number(evidence.applicable_from_ms))||Number(evidence.applicable_from_ms)>observed||evidence.applicable_to_ms!==null&&evidence.applicable_to_ms!==undefined&&(!Number.isSafeInteger(Number(evidence.applicable_to_ms))||Number(evidence.applicable_to_ms)<observed)))throw Error("价格须选择该证券、该时点适用的已归档公共事实证据");
 if(storageKind==="ordinary"&&[budget,reserve,liquidity,positionLimit,concentrationLimit].some(value=>value!==null))throw Error("普通观察的私人资金、流动性和仓位条件须保持未知");
 if(!draft.reason.trim())throw Error("请填写本次机会观察与未知项的审阅依据");
 return {id:id(),scope,valuation:{id:publication.id,fingerprint:await fingerprint(publication)},recorded_ms:now,observed_ms:observed,valid_until_ms:validUntil,price,currency:publication.frozen_candidate.currency,price_evidence:evidence?{evidence_id:evidence.id,fingerprint:await fingerprint(evidence)}:null,thesis_health:draft.thesisHealth,evidence_quality:draft.evidenceQuality,latest_financials_processed:decision(draft.financials),cooldown_elapsed:decision(draft.cooldown),order_budget:budget,investable_cash:null,minimum_cash_reserve:reserve,liquidity_capacity:liquidity,portfolio_value:null,position_value:null,concentration_value:null,position_limit:positionLimit,concentration_limit:concentrationLimit,assessment_reason:draft.reason.trim(),recorded_by:scope.owner};
}

export function OpportunityObservationForm({scope,publications,research,source,disabled,onPrepare,onEdit,savedRevision=0,storageKind="identity"}:{scope:Scope;publications:RecordValue[];research:{kind:string;fact:RecordValue}[];source:RecordValue|null;disabled:boolean;onPrepare:(observation:RecordValue)=>Promise<void>;onEdit:()=>void;savedRevision?:number;storageKind?:"identity"|"ordinary"}){
 const [draft,setDraft]=useState<Draft>(empty),[reviewed,setReviewed]=useState(false),[message,setMessage]=useState("");
 const baseline=useRef(draft);
 useJournalDraft(!sameValuationDraft(draft,baseline.current)||reviewed);
 useEffect(()=>{if(savedRevision){const cleared=empty();baseline.current=cleared;setDraft(cleared);setReviewed(false);setMessage("机会观察已精确重读，当前表单已清空。")}},[savedRevision]);
 useEffect(()=>{setReviewed(false)},[source?.summary_id,source?.summary_fingerprint]);
 function edit<K extends keyof Draft>(key:K,value:Draft[K]){setDraft(previous=>({...previous,[key]:value}));setReviewed(false);setMessage("");onEdit()}
 async function submit(){try{if(!source&&storageKind==="identity")throw Error("请先读取已冻结组合及当前证券的精确来源");const observation=await createOpportunityObservation(draft,scope,publications,research,source,Date.now(),storageKind);await onPrepare(observation)}catch(error){setMessage(String(error))}}
 const observed=storageKind==="ordinary"?Date.parse(`${draft.observedAt}Z`):source?Number(source.as_of_ms):NaN;
 const evidence=research.filter(item=>item.kind==="evidence"&&item.fact.kind==="public_fact"&&item.fact.scope?.owner===scope.owner&&item.fact.scope?.catalog===scope.catalog&&item.fact.scope?.entity===scope.entity&&Number.isSafeInteger(observed)&&Number.isSafeInteger(Number(item.fact.applicable_from_ms))&&Number(item.fact.applicable_from_ms)<=observed&&(item.fact.applicable_to_ms==null||Number.isSafeInteger(Number(item.fact.applicable_to_ms))&&Number(item.fact.applicable_to_ms)>=observed));
 const choose=(key:"thesisHealth"|"evidenceQuality"|"financials"|"cooldown",label:string,items:[string,string][])=> <label>{label}<select aria-label={label} value={draft[key]} disabled={disabled} onChange={event=>edit(key,event.target.value)}>{items.map(([value,text])=><option key={value} value={value}>{text}</option>)}</select></label>;
 const amount=(key:"price"|"orderBudget"|"reserve"|"liquidity"|"positionLimit"|"concentrationLimit",label:string)=> <label>{label}<input aria-label={label} inputMode="decimal" value={draft[key]} disabled={disabled} onChange={event=>edit(key,event.target.value)}/></label>;
 return <section className="opportunity-observation-form workspace-form-layout" aria-label="人工机会观察表单"><h3>人工机会观察</h3><p>选择已确认估值和适用时点的价格来源。未填写的条件保持未知，预览后由本人确认保存。</p><details className="opportunity-price-guidance"><summary>价格来源核对</summary><p>价格由本人输入，程序核对证据身份、范围与适用时点。证据原文须包含相同价格、币种和时点；收入或成本增长不能充当价格来源。</p></details>
 <label>观察所用正式估值<select aria-label="观察所用正式估值" value={draft.publicationId} disabled={disabled} onChange={event=>edit("publicationId",event.target.value)}><option value="">请选择</option>{publications.map(item=><option key={item.id} value={item.id}>已确认 v{item.version}</option>)}</select></label>
 <p>观察类型：{storageKind==="ordinary"?"普通观察；没有已授权私人现金与组合，资金、流动性和仓位条件保持未知。":"私人冻结组合观察"}</p>
 {storageKind==="ordinary"&&<label>价格观察时点（UTC）<WorkspaceDateTimeField aria-label="价格观察时点 UTC" type="datetime-local" value={draft.observedAt??""} disabled={disabled} onChange={event=>edit("observedAt",event.target.value)}/></label>}
 {storageKind==="identity"&&<p>冻结组合来源：{source?`${source.summary_id} · ${new Date(Number(source.as_of_ms)).toISOString()} · ${source.report_currency}`:"尚未读取；请先在上方选择冻结汇总并读取证券来源"}</p>}
 {amount("price","观察价格")}{draft.price.trim()&&<label>价格公共事实证据<select aria-label="价格公共事实证据" value={draft.evidenceId} disabled={disabled} onChange={event=>edit("evidenceId",event.target.value)}><option value="">请选择已归档证据</option>{evidence.map(item=><option key={item.fact.id} value={item.fact.id}>{item.fact.title??item.fact.id} · {item.fact.id}</option>)}</select></label>}
 {choose("thesisHealth","研究结论有效性",[["unknown","未知"],["valid","本人核对有效"],["invalid","失效"]])}{choose("evidenceQuality","证据质量",[["unknown","未知"],["complete","本人核对完整"],["weak","薄弱"]])}{choose("financials","最新财报已处理",[["unknown","未知"],["yes","是"],["no","否"]])}{choose("cooldown","冷静期已过",[["unknown","未知"],["yes","是"],["no","否"]])}
 {storageKind==="identity"&&<>{amount("orderBudget","含费税订单预算")}{amount("reserve","最低现金保留")}{amount("liquidity","可执行流动性")}{amount("positionLimit","仓位上限（0 至 1）")}{amount("concentrationLimit","集中度上限（0 至 1）")}</>}
 <label>观察有效期（UTC）<WorkspaceDateTimeField aria-label="观察有效期 UTC" type="datetime-local" value={draft.validUntil} disabled={disabled} onChange={event=>edit("validUntil",event.target.value)}/></label><label>审阅依据及未知项<input aria-label="机会观察审阅依据" value={draft.reason} disabled={disabled} onChange={event=>edit("reason",event.target.value)}/></label>
 <label className="opportunity-review-check"><input type="checkbox" aria-label="确认人工机会条件" checked={reviewed} disabled={disabled} onChange={event=>{setReviewed(event.target.checked);onEdit()}}/>{storageKind==="ordinary"?"我已核对正式估值、价格来源、观察时点与未知项":"我已核对正式估值、冻结组合、证据、风险与未知项"}</label><WorkspaceFormActions><button type="button" disabled={disabled||(storageKind==="identity"&&!source)||!draft.publicationId||!reviewed} onClick={()=>void submit()}>预览人工机会观察条件</button></WorkspaceFormActions>{message&&<p role="alert">{message}</p>}</section>;
}
