import {ResearchDocumentPreview} from "./ResearchDocumentPreview";

type Fact={kind:string;fact:Record<string,unknown>};
type Anchor={id:string;fingerprint:string};
type Scope={owner:string;catalog:string;entity:string};
const stamp=(value:unknown)=>typeof value==="number"&&Number.isFinite(value)&&Math.abs(value)<=8.64e15?new Date(value).toISOString():"未提供";
const value=(record:Record<string,unknown>,key:string)=>typeof record[key]==="string"?record[key]:"未提供";
const source=(record:Record<string,unknown>)=>{const reference=record.source;if(!reference||typeof reference!=="object")return "未提供";const candidate=reference as Record<string,unknown>;return typeof candidate.url==="string"?candidate.url:typeof candidate.archive==="string"?`本地档案：${candidate.archive}`:"未提供";};
const anchor=(value:unknown):Anchor|null=>{if(!value||typeof value!=="object")return null;const item=value as Record<string,unknown>;return typeof item.id==="string"&&typeof item.fingerprint==="string"?{id:item.id,fingerprint:item.fingerprint}:null;};
const evidenceAnchor=(value:unknown):{evidence_id:string;fingerprint:string}|null=>{if(!value||typeof value!=="object")return null;const item=value as Record<string,unknown>;return typeof item.evidence_id==="string"&&typeof item.fingerprint==="string"?{evidence_id:item.evidence_id,fingerprint:item.fingerprint}:null;};
const scope=(value:unknown):Scope|null=>{if(!value||typeof value!=="object")return null;const item=value as Record<string,unknown>;return typeof item.owner==="string"&&typeof item.catalog==="string"&&typeof item.entity==="string"?{owner:item.owner,catalog:item.catalog,entity:item.entity}:null;};
const sameScope=(left:Scope|null,right:Scope|null)=>!!left&&!!right&&left.owner===right.owner&&left.catalog===right.catalog&&left.entity===right.entity;
const sameAnchor=(left:Anchor|null,right:Anchor|null)=>!!left&&!!right&&left.id===right.id&&left.fingerprint===right.fingerprint;

/** The domain already verifies the opaque EvidenceAnchor fingerprint before exposing valuation_view. */
export function OpportunityPriceEvidence({opportunity,research}:{opportunity:Record<string,unknown>;research:Fact[]}){
 const observation=opportunity.observation as Record<string,unknown>|undefined;
 const observationId=typeof observation?.id==="string"?observation.id:"未提供";
 const request=opportunity.request as Record<string,unknown>|undefined;
 const reportValuation=anchor(opportunity.valuation),observationValuation=anchor(observation?.valuation),observationScope=scope(observation?.scope),priceEvidence=evidenceAnchor(observation?.price_evidence);
 if(!observation||request?.observation_id!==observationId||!sameScope(scope(request?.scope),observationScope)||!sameAnchor(reportValuation,observationValuation))return <section aria-label={`机会价格证据 ${observationId}`} role="status"><h4>机会价格证据追溯</h4><p>当前机会报告与其请求、范围或冻结估值锚点不一致；不显示可能错属的价格证据、原报告或正文。</p></section>;
 if(!priceEvidence)return <section aria-label={`机会价格证据 ${observationId}`}><h4>机会价格证据追溯</h4><p>此精确机会观察未提供价格证据锚点；价格门禁会保持未知，不能用当前其他价格、行情或证据补写。</p></section>;
 const evidence=research.find(item=>item.kind==="evidence"&&item.fact.id===priceEvidence.evidence_id)?.fact;
 if(!evidence)return <section aria-label={`机会价格证据 ${observationId}`}><h4>机会价格证据追溯</h4><p>冻结价格证据 ID：{priceEvidence.evidence_id}；指纹 {priceEvidence.fingerprint}。</p><p role="status">当前估值读取范围没有同 ID 的研究证据。保留冻结锚点，不会改用相近资料、当前行情或其他机会观察。</p></section>;
 const originalId=typeof evidence.original_report_id==="string"?evidence.original_report_id:"",original=research.find(item=>item.kind==="original"&&item.fact.id===originalId)?.fact;
 if(!original||!sameScope(scope(evidence.scope),observationScope)||!sameScope(scope(original.scope),observationScope))return <section aria-label={`机会价格证据 ${observationId}`} role="status"><h4>机会价格证据追溯</h4><p>冻结价格证据的原报告根缺失、错属或与机会范围不一致；不显示该证据正文，也不以其他原报告补写。</p></section>;
 return <section aria-label={`机会价格证据 ${observationId}`}><h4>机会价格证据追溯</h4><p>冻结价格证据 ID：{priceEvidence.evidence_id}；指纹 {priceEvidence.fingerprint}。领域读取已按该不可变锚点校验；前端不重算或替换其指纹。</p><p>冻结估值 {reportValuation?.id??"未提供"} · 精确机会 {observationId} · 原报告根 {originalId}。</p><p>当前同 ID 证据：{value(evidence,"title")} · {value(evidence,"kind")} · 来源 {source(evidence)}。</p><p>价格观察时点 {stamp(observation.observed_ms)}；证据适用 {stamp(evidence.applicable_from_ms)} 至 {evidence.applicable_to_ms===null?"未指定结束":stamp(evidence.applicable_to_ms)}。</p><ResearchDocumentPreview kind="evidence" fact={evidence}/><ResearchDocumentPreview kind="original" fact={original}/><details><summary>冻结锚点、原报告根与当前证据字段</summary><pre style={{whiteSpace:"pre-wrap",overflowWrap:"anywhere",maxHeight:320,overflow:"auto"}}>{JSON.stringify({valuation:reportValuation,observation_id:observationId,price_evidence:priceEvidence,evidence,original},null,2)}</pre></details></section>;
}
