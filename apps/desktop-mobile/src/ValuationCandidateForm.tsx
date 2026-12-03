import {ResearchSelect} from './ResearchSelect';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {usePrivateValuationCheckpoint} from './PrivateValuationCheckpoint';
import {ordinaryValuationCheckpoint} from './ordinaryValuationCheckpoint';
import {useState,useEffect,useRef} from "react";
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {formatWorkspaceTime} from './workspaceTime';
import './valuation-candidate-layout.css';
const scenarioNames={Bear:'悲观',Base:'基准',Bull:'乐观'} as const;
import {useJournalDraft} from "./JournalDraftState";
import {sameValuationDraft} from "./valuationDraftReceipt";

type Fact=Record<string,any>;
type Scope={owner:string;catalog:string;entity:string};
type Draft={basePublication:string;thesisId:string;financialEvidenceIds:string[];model:"price_earnings"|"equity_free_cash_flow_multiple"|"fcff_forward_multiple"|"fcff_dcf";applicability:"normalized_positive_non_financial"|"financial_business";applicabilityReason:string;currency:string;asOf:string;validUntil:string;values:string[];multiples:string[];annualFcff:string[];terminalGrowth:string[];discountRate:string;monetaryUnit:"units"|"thousands"|"millions";shareUnit:"units"|"thousands"|"millions";cash:string;debt:string;shares:string;dilution:string;idealMargin:string;attractiveMargin:string;assumptions:string;risks:string;reason:string};
const empty=(currency:string):Draft=>({basePublication:"",thesisId:"",financialEvidenceIds:[],model:"price_earnings",applicability:"normalized_positive_non_financial",applicabilityReason:"",currency,asOf:"",validUntil:"",values:["","",""],multiples:["","",""],annualFcff:["","",""],terminalGrowth:["","",""],discountRate:"",monetaryUnit:"units",shareUnit:"units",cash:"",debt:"",shares:"",dilution:"",idealMargin:"",attractiveMargin:"",assumptions:"",risks:"",reason:""});
const decimal=(value:string)=>/^\d+(?:\.\d+)?$/.test(value.trim())&&Number.isFinite(Number(value))?value.trim():null;
const id=()=>crypto.randomUUID().replaceAll("-","");
async function fingerprint(value:Fact){const receipt=value.reference_fingerprint;if(typeof receipt!=="string"||! /^[0-9a-f]{64}$/.test(receipt))throw Error("未取得正式研究版本的核对指纹，请重新读取估值资料");return receipt}
function financialFacts(thesis:Fact|undefined,research:Fact[],scope:Scope,asOf:number){
 if(!thesis?.frozen_candidate||!Number.isFinite(asOf))return [];
 const anchors=new Map<string,Fact>();
 for(const item of thesis.frozen_candidate.evidence??[])if(item.anchor?.evidence_id)anchors.set(item.anchor.evidence_id,item.anchor);
 return research.filter(item=>{const fact=item.fact,anchor=anchors.get(fact?.id);return item.kind==="evidence"&&anchor?.fingerprint&&fact?.kind==="public_fact"&&fact.scope?.owner===scope.owner&&fact.scope?.catalog===scope.catalog&&fact.scope?.entity===scope.entity&&Number.isSafeInteger(Number(fact.applicable_from_ms))&&Number(fact.applicable_from_ms)<=asOf&&(fact.applicable_to_ms==null||Number.isSafeInteger(Number(fact.applicable_to_ms))&&Number(fact.applicable_to_ms)>=asOf)}).map(item=>({fact:item.fact,anchor:anchors.get(item.fact.id)}));
}

function revisionBases(publications:Fact[],scope:Scope){
 const latest=new Map<string,Fact>();
 for(const publication of publications){
  const candidate=publication.frozen_candidate;
  if(!candidate||!sameValuationDraft(candidate.scope,scope)||! /^[0-9a-f]{32}$/.test(publication.id)||! /^[0-9a-f]{32}$/.test(candidate.valuation_id)||!Number.isSafeInteger(publication.version)||publication.version<1)continue;
  const previous=latest.get(candidate.valuation_id);
  if(!previous||publication.version>previous.version)latest.set(candidate.valuation_id,publication);
 }
 return [...latest.values()];
}

export async function createValuationCandidate(draft:Draft,scope:Scope,theses:Fact[],research:Fact[],now=Date.now(),publications:Fact[]=[]){
 const base=draft.basePublication?revisionBases(publications,scope).find(item=>item.id===draft.basePublication):undefined;
 if(draft.basePublication&&!base)throw Error("修订基础版本已变化或不属于当前证券，请重读后重新选择；原输入保留");
 const thesis=theses.find(item=>item.id===draft.thesisId);
 if(!thesis?.frozen_candidate||!Array.isArray(thesis.frozen_candidate.evidence))throw Error("请选择含证据的正式研究 版本");
 if(thesis.frozen_candidate.scope?.owner!==scope.owner||thesis.frozen_candidate.scope?.catalog!==scope.catalog||thesis.frozen_candidate.scope?.entity!==scope.entity)throw Error("正式研究 不属于当前证券");
 const asOf=Date.parse(draft.asOf),validUntil=Date.parse(draft.validUntil);
 if(!Number.isFinite(asOf)||!Number.isFinite(validUntil)||asOf>now||validUntil<now)throw Error("估值时点不能晚于现在，有效期须晚于现在");
 if(typeof thesis.confirmed_ms==="number"&&Number.isFinite(thesis.confirmed_ms)&&thesis.confirmed_ms>asOf)throw Error("估值时点早于所选正式研究 发布时点");
 const values=draft.values.map(decimal),multiples=draft.multiples.map(decimal);
 const dcf=draft.model==="fcff_dcf",direct=draft.model==="price_earnings"||draft.model==="equity_free_cash_flow_multiple";
 const cash=decimal(draft.cash),debt=decimal(draft.debt),shares=decimal(draft.shares),dilution=decimal(draft.dilution);
 if(!direct&&(draft.applicability!=="normalized_positive_non_financial"||cash===null||debt===null||shares===null||dilution===null||Number(shares)<=0))throw Error("FCFF 模型仅适用已说明的非金融企业，并须填写净现金桥与正股本");
 const ideal=decimal(draft.idealMargin),attractive=decimal(draft.attractiveMargin);
 if(!dcf&&(values.some(value=>value===null||Number(value)<=0)||multiples.some(value=>value===null||Number(value)<=0)))throw Error("请填写三个情景中大于零的每股输入或 FCFF，以及估值倍数");
 if(!dcf&&(values.some((value,index)=>index>0&&Number(value)<Number(values[index-1]))||multiples.some((value,index)=>index>0&&Number(value)<Number(multiples[index-1]))))throw Error("悲观、基准、乐观 输入和倍数须依次递增");
 const annualFcff=dcf?draft.annualFcff.map(path=>path.split(/[,，\s]+/).map(decimal)):[];
 const years=dcf?annualFcff[0].length:1;
 const growth=dcf?draft.terminalGrowth.map(decimal):[],discount=dcf?decimal(draft.discountRate):null;
 if(dcf&&(years<1||years>10||annualFcff.some(path=>path.length!==years||path.some(value=>value===null||Number(value)<=0))))throw Error("DCF 三个情景须填写相同年数（1–10 年）的正向逐年 FCFF");
 if(dcf&&(discount===null||Number(discount)<=0.01||Number(discount)>=0.99||growth.some(value=>value===null||Number(value)<0||Number(value)>=Number(discount)-0.01)))throw Error("DCF 折现率须大于 1% 且小于 99%，各永续增长率须低于折现率减 1%");
 if(ideal===null||attractive===null||Number(ideal)<0||Number(ideal)>=Number(attractive)||Number(attractive)>=1)throw Error("安全边际须满足 0 ≤ 理想边际 < 吸引力边际 < 1");
 const assumptions=draft.assumptions.split(/\r?\n/).map(value=>value.trim()).filter(Boolean),risks=draft.risks.split(/\r?\n/).map(value=>value.trim()).filter(Boolean);
 if(!draft.applicabilityReason.trim()||!draft.currency.trim()||!assumptions.length||!risks.length||!draft.reason.trim())throw Error("请填写适用性理由、币种、假设、风险和保存理由");
 const eligible=financialFacts(thesis,research,scope,asOf);
 const selected=new Set(draft.financialEvidenceIds);
 if(!selected.size||selected.size!==draft.financialEvidenceIds.length||selected.size>128||[...selected].some(evidenceId=>!eligible.some(item=>item.fact.id===evidenceId)))throw Error("请明确选择当前证券和估值时点适用的已归档公共财务事实证据");
 const evidence=eligible.filter(item=>selected.has(item.fact.id)).map(item=>item.anchor);
 return {id:id(),scope,valuation_id:base?.frozen_candidate.valuation_id??id(),base_publication:base?.id??null,thesis:{id:thesis.id,fingerprint:await fingerprint(thesis)},financial_evidence:evidence,applicability:draft.applicability,applicability_reason:draft.applicabilityReason.trim(),model:draft.model,currency:draft.currency.trim().toUpperCase(),monetary_unit:direct?null:draft.monetaryUnit,share_unit:direct?null:draft.shareUnit,as_of_ms:asOf,forecast_start_ms:asOf,forecast_end_ms:asOf+years*365*86400000,created_ms:now,valid_until_ms:validUntil,scenarios:direct||dcf?[{fcff:null,multiple:null},{fcff:null,multiple:null},{fcff:null,multiple:null}]:values.map((fcff,index)=>({fcff,multiple:multiples[index]})),per_share_scenarios:direct?values.map((value,index)=>({value,multiple:multiples[index]})):null,dcf:dcf?{discount_rate:discount,scenarios:annualFcff.map((path,index)=>({annual_fcff:path,terminal_growth:growth[index]}))}:null,excess_cash:direct?null:cash,interest_bearing_debt:direct?null:debt,basic_shares:direct?null:shares,incremental_dilution:direct?null:dilution,ideal_margin:ideal,attractive_margin:attractive,assumptions,risks,author:{kind:"human",user_id:scope.owner},reason:draft.reason.trim()};
}

export function ValuationCandidateForm({scope,theses,research,publications=[],currency,disabled,onSave,onVerify,ordinaryDraftNamespace,privateDraftEnabled=true,requestedThesisId}:{scope:Scope;requestedThesisId?:string;theses:Fact[];research:Fact[];publications?:Fact[];currency:string;disabled:boolean;ordinaryDraftNamespace?:string;privateDraftEnabled?:boolean;onSave:(candidate:Record<string,unknown>)=>Promise<void>;onVerify:(candidateId:string,candidate:Record<string,unknown>)=>Promise<boolean>}){
 const [recovery]=useState(()=>{try{return {checkpoint:ordinaryDraftNamespace?ordinaryValuationCheckpoint(ordinaryDraftNamespace,scope,empty(currency)):null,error:""}}catch(error){return {checkpoint:null,error:`估值未决输入未恢复：${String(error)}；原记录保留，请重新读取。`}}});
 const [draft,setDraft]=useState<Draft>(()=>recovery.checkpoint?.snapshot?.input??empty(currency)),[confirmed,setConfirmed]=useState(false),[saving,setSaving]=useState(false),[message,setMessage]=useState(recovery.error),[pending,setPending]=useState<Record<string,unknown>|null>(()=>recovery.checkpoint?.snapshot?.candidate??null),[uncertain,setUncertain]=useState(Boolean(recovery.checkpoint?.snapshot));
 const privateCheckpoint=usePrivateValuationCheckpoint(scope,empty(currency),privateDraftEnabled&&!ordinaryDraftNamespace,snapshot=>{setDraft(snapshot.input);setPending(snapshot.candidate);setConfirmed(false);setUncertain(true);});
 const automaticBaseline=useRef(empty(currency));
 const requestedThesis=theses.find(item=>item.id===requestedThesisId&&sameValuationDraft(item.frozen_candidate?.scope,scope));
 const untouched=sameValuationDraft(draft,automaticBaseline.current)&&!confirmed&&!pending&&!uncertain&&!saving;
 useEffect(()=>{
  if(!requestedThesis||!privateCheckpoint.ready||disabled||!untouched)return;
  const next={...empty(currency),thesisId:requestedThesis.id};automaticBaseline.current=next;setDraft(next);
 },[requestedThesis?.id,privateCheckpoint.ready,disabled,untouched,currency]);
 useJournalDraft(!sameValuationDraft(draft,automaticBaseline.current)||confirmed||Boolean(pending),uncertain||(saving&&Boolean(pending)));
 async function clearSaved(){await privateCheckpoint.clear();recovery.checkpoint?.clear();automaticBaseline.current=empty(currency);setDraft(empty(currency));setPending(null);setConfirmed(false);setUncertain(false)}
 const change=<K extends keyof Draft>(field:K,value:Draft[K])=>{setDraft(previous=>({...previous,[field]:value}));setConfirmed(false);setPending(null);setMessage("")};
 async function save(){setSaving(true);setMessage("");let candidate=pending;try{candidate??=await createValuationCandidate(draft,scope,theses,research,Date.now(),publications);setPending(candidate);await privateCheckpoint.save({input:draft,candidate});recovery.checkpoint?.save({input:draft,candidate});await onSave(candidate);await clearSaved();setMessage("")}catch(error){if(candidate)setUncertain(true);setMessage(candidate?`保存状态尚未确认：${error instanceof Error?error.message:String(error)}。请先核对候选状态。`:error instanceof Error?error.message:String(error))}finally{setSaving(false)}}
 async function verify(){if(!pending)return;setSaving(true);try{const found=await onVerify(String(pending.id),pending);if(found){await clearSaved();setMessage("")}else {await privateCheckpoint.clear();setUncertain(false);setMessage("重读后未找到此候选，可使用同一候选编号 重试保存。")}}catch(error){setMessage(`核对失败：${error instanceof Error?error.message:String(error)}`)}finally{setSaving(false)}}
 const locked=disabled||saving||uncertain||Boolean(recovery.error)||!privateCheckpoint.ready;
 const pe=draft.model==="price_earnings",dcf=draft.model==="fcff_dcf",fcff=draft.model==="fcff_forward_multiple",enterprise=fcff||dcf,name=pe?"P/E":fcff?"EV/FCFF":dcf?"DCF":"股权 P/FCF",chosen=theses.find(item=>item.id===draft.thesisId),eligible=financialFacts(chosen,research,scope,Date.parse(draft.asOf));
 return <section aria-label="人工估值候选表单" aria-busy={saving} className="valuation-candidate-form workspace-form-layout">
 {requestedThesisId&&requestedThesisId!==draft.thesisId&&<p role="status">{requestedThesis?"已保留当前估值输入；如需引用刚阅读的研究，请在正式研究版本中选择。":"刚阅读的正式研究版本未在当前估值来源中找到，请重新读取来源后核对。"}</p>}
 {privateCheckpoint.notice&&<p role="alert">{privateCheckpoint.notice}</p>}
 {!privateCheckpoint.ready&&<button type="button" disabled={saving||disabled} onClick={privateCheckpoint.retry}>重读估值未决输入</button>}
 <p className="valuation-candidate-intro">先保存候选，再审阅程序计算与敏感性；不会自动发布。</p>
 <WorkspaceFormSection title="模型与研究版本">
 {!theses.length&&<p className="valuation-candidate-hint">当前证券尚无正式研究版本。请先在公司研究中确认研究，再填写估值假设。</p>}
 {publications.length>0&&<label>修订基础版本<ResearchSelect label="修订基础估值版本" value={draft.basePublication} disabled={locked} onValueChange={value=>change("basePublication",value)}><option value="">新建独立估值</option>{revisionBases(publications,scope).map(item=><option key={item.id} value={item.id}>{item.frozen_candidate.model==='price_earnings'?'P/E':item.frozen_candidate.model==='fcff_dcf'?'DCF':item.frozen_candidate.model==='equity_free_cash_flow_multiple'?'股权 P/FCF':'EV/FCFF'} · v{item.version} · {formatWorkspaceTime(item.confirmed_ms)}</option>)}</ResearchSelect></label>}
 {draft.basePublication&&<p className="valuation-candidate-hint">修订沿用所选估值系列；请核对本次输入与证据，保存候选后另行确认发布。原正式版本保留。</p>}
 <label>估值模型<ResearchSelect label="人工估值模型" value={draft.model} disabled={locked} onValueChange={value=>change("model",value as Draft["model"])}><option value="price_earnings">P/E · 常态每股收益</option><option value="equity_free_cash_flow_multiple">股权 P/FCF · 常态每股自由现金流</option><option value="fcff_forward_multiple">EV/FCFF · 企业自由现金流倍数</option><option value="fcff_dcf">DCF · 企业自由现金流折现</option></ResearchSelect></label>
 <label>正式研究版本<ResearchSelect label="估值正式研究" value={draft.thesisId} disabled={locked} onValueChange={value=>{setDraft(previous=>({...previous,thesisId:value,financialEvidenceIds:[]}));setConfirmed(false);setPending(null);setMessage("")}}><option value="">请选择</option>{theses.map(item=><option key={item.id} value={item.id}>{item.frozen_candidate?.title??'研究版本'} · v{item.version}</option>)}</ResearchSelect></label>
 <label>企业类型<ResearchSelect label="估值企业类型" value={draft.applicability} disabled={locked} onValueChange={value=>change("applicability",value as Draft["applicability"])}><option value="normalized_positive_non_financial">非金融企业</option><option value="financial_business" disabled={enterprise}>金融企业（仅直接每股模型）</option></ResearchSelect></label>
 <label>每股价值币种<input aria-label="估值币种" value={draft.currency} disabled={locked} onChange={event=>change("currency",event.target.value)}/></label>
 <label>估值时点（本机时间，精确到秒）<WorkspaceDateTimeField aria-label="估值时点" type="datetime-local" step="1" value={draft.asOf} disabled={locked} onChange={event=>change("asOf",event.target.value)}/></label>
 <label>候选有效期<WorkspaceDateTimeField aria-label="估值有效期" type="datetime-local" value={draft.validUntil} disabled={locked} onChange={event=>change("validUntil",event.target.value)}/></label>
 <label className="valuation-candidate-wide-field">适用性理由<textarea aria-label="估值适用性理由" value={draft.applicabilityReason} disabled={locked} onChange={event=>change("applicabilityReason",event.target.value)}/></label>
 {draft.thesisId&&<details className="valuation-input-reference"><WorkspaceDisclosureSummary>研究版本与时间口径</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[
 ['研究证据引用',`${chosen?.frozen_candidate?.evidence?.length??0} 条`],['正式研究发布',typeof chosen?.confirmed_ms==='number'&&Number.isFinite(chosen.confirmed_ms)?formatWorkspaceTime(chosen.confirmed_ms):'发布时间未返回，由计算层核对'],
 ['估值时点（UTC）',draft.asOf&&Number.isFinite(Date.parse(draft.asOf))?new Date(draft.asOf).toISOString():'尚未填写'],
 ]}/></details>}
 </WorkspaceFormSection>
 {draft.thesisId&&<WorkspaceFormSection title="财务事实引用">
 <p>仅选择当前证券、估值时点适用的已归档公共财务事实；观点与推断不能替代财务事实。</p>
 {eligible.length?eligible.map(({fact})=><div className="valuation-evidence-choice" key={fact.id}><label><input type="checkbox" aria-label={`财务证据 ${fact.id}`} checked={draft.financialEvidenceIds.includes(fact.id)} disabled={locked} onChange={event=>change("financialEvidenceIds",event.target.checked?[...draft.financialEvidenceIds,fact.id]:draft.financialEvidenceIds.filter(value=>value!==fact.id))}/><span>{fact.title??'财务事实标题待核对'}</span></label><details><WorkspaceDisclosureSummary>来源定位与适用时间</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[
 ['证据记录',fact.id],['适用开始',formatWorkspaceTime(fact.applicable_from_ms)],['适用结束',fact.applicable_to_ms==null?'未设结束时间':formatWorkspaceTime(fact.applicable_to_ms)],
 ]}/></details></div>):<p role="status">当前估值时点没有可选的已归档公共事实；请先核对研究证据与适用区间。</p>}
 </WorkspaceFormSection>}
 {enterprise&&<WorkspaceFormSection title="净现金与股本桥"><p>金额与股数均按所选单位填写，含现金、债务及增量稀释；不自动推断。</p><label>金额单位<ResearchSelect label="FCFF 金额单位" value={draft.monetaryUnit} disabled={locked} onValueChange={value=>change("monetaryUnit",value as Draft["monetaryUnit"])}><option value="units">基础币种单位</option><option value="thousands">千</option><option value="millions">百万</option></ResearchSelect></label><label>股数单位<ResearchSelect label="FCFF 股数单位" value={draft.shareUnit} disabled={locked} onValueChange={value=>change("shareUnit",value as Draft["shareUnit"])}><option value="units">股</option><option value="thousands">千股</option><option value="millions">百万股</option></ResearchSelect></label>{([['cash','超额现金'],['debt','有息债务'],['shares','基础股数'],['dilution','增量稀释股数']] as const).map(([key,label])=><label key={key}>{label}<input aria-label={`FCFF ${label}`} inputMode="decimal" value={draft[key]} disabled={locked} onChange={event=>change(key,event.target.value)}/></label>)}</WorkspaceFormSection>}
 <WorkspaceFormSection title="估值情景">
 {dcf&&<label>WACC 折现率（0–1）<input aria-label="DCF 折现率" inputMode="decimal" value={draft.discountRate} disabled={locked} onChange={event=>change("discountRate",event.target.value)}/></label>}
 <div className="valuation-scenario-group">{(["Bear","Base","Bull"] as const).map((scenario,index)=><fieldset className="valuation-scenario-fields" key={scenario}><legend>{(['悲观','基准','乐观'] as const)[index]}情景</legend>{dcf?<><label>逐年 FCFF（按年度顺序，以逗号分隔，1–10 年）<textarea aria-label={`${scenarioNames[scenario]} 逐年 FCFF`} value={draft.annualFcff[index]} disabled={locked} onChange={event=>change("annualFcff",draft.annualFcff.map((value,i)=>i===index?event.target.value:value))}/></label><label>永续增长率（0–1）<input aria-label={`${scenarioNames[scenario]} 永续增长率`} inputMode="decimal" value={draft.terminalGrowth[index]} disabled={locked} onChange={event=>change("terminalGrowth",draft.terminalGrowth.map((value,i)=>i===index?event.target.value:value))}/></label></>:<><label>{fcff?"下一年常态 FCFF":`常态每股${pe?"收益":"自由现金流"}`}<input aria-label={fcff?`${scenarioNames[scenario]} FCFF`:`${scenarioNames[scenario]} 每股${pe?"收益":"自由现金流"}`} inputMode="decimal" value={draft.values[index]} disabled={locked} onChange={event=>change("values",draft.values.map((value,i)=>i===index?event.target.value:value))}/></label><label>{name} 倍数<input aria-label={`${scenarioNames[scenario]} ${name} 倍数`} inputMode="decimal" value={draft.multiples[index]} disabled={locked} onChange={event=>change("multiples",draft.multiples.map((value,i)=>i===index?event.target.value:value))}/></label></>}</fieldset>)}</div>
 </WorkspaceFormSection>
 <WorkspaceFormSection title="安全边际与假设">
 <label>理想安全边际（0–1）<input aria-label="估值理想边际" inputMode="decimal" value={draft.idealMargin} disabled={locked} onChange={event=>change("idealMargin",event.target.value)}/></label><label>吸引力安全边际（0–1）<input aria-label="估值吸引力边际" inputMode="decimal" value={draft.attractiveMargin} disabled={locked} onChange={event=>change("attractiveMargin",event.target.value)}/></label>
 <label>关键假设（每行一项）<textarea aria-label="估值关键假设" value={draft.assumptions} disabled={locked} onChange={event=>change("assumptions",event.target.value)}/></label><label>主要风险（每行一项）<textarea aria-label="估值主要风险" value={draft.risks} disabled={locked} onChange={event=>change("risks",event.target.value)}/></label><label className="valuation-candidate-wide-field">保存理由<textarea aria-label="估值保存理由" value={draft.reason} disabled={locked} onChange={event=>change("reason",event.target.value)}/></label>
 </WorkspaceFormSection>
 <WorkspaceFormSection title="保存复核">
 <label><input type="checkbox" aria-label="确认保存估值候选" checked={confirmed} disabled={locked} onChange={event=>setConfirmed(event.target.checked)}/>本人已核对输入与引用证据，仅保存候选供计算与审阅</label>
 {saving&&<p role="status">正在保存或核对，请稍候。</p>}
 {message&&<p role="status">{message}</p>}
 <WorkspaceFormActions><button disabled={locked||!confirmed||!draft.thesisId} onClick={()=>void save()}>保存估值候选</button>{uncertain&&<button disabled={disabled||saving} onClick={()=>void verify()}>核对估值候选保存状态</button>}</WorkspaceFormActions>
 </WorkspaceFormSection>
 </section>;
}
