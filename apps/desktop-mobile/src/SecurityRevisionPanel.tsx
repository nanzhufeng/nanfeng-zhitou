import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './security-revision-layout.css';
import {useEffect, useRef, useState} from "react";
import type {LedgerResponse, Security} from "./Ledger";
import {MarketTimezoneSelect} from "./MarketTimezoneSelect";
import {useJournalDraft} from "./JournalDraftState";
import {sameFundDraft} from "./fundDraftReceipt";
import {foundationRecord,type FoundationQuery} from "./foundationReceipt";
import {FoundationHistory} from "./FoundationHistory";

export type SecurityRevisionPreview={owner:string;proof:string;publication_fingerprint:string;token:string;prepared_ms:number;change:"symbol"|"listing";before:Security;after:Security};
const localTime=(ms:number)=>{const value=new Date(ms);return `${value.getFullYear()}-${String(value.getMonth()+1).padStart(2,"0")}-${String(value.getDate()).padStart(2,"0")}T${String(value.getHours()).padStart(2,"0")}:${String(value.getMinutes()).padStart(2,"0")}`};

export function SecurityRevisionPanel({owner,securities,readonly,request}:{owner?:string;securities:Security[];readonly:boolean;request:(request:Record<string,unknown>)=>Promise<LedgerResponse>}){
  const choices=securities.filter(value=>value.editable);
  const [listing,setListing]=useState(""),[symbol,setSymbol]=useState(""),[venue,setVenue]=useState(""),[currency,setCurrency]=useState(""),[timezone,setTimezone]=useState(""),[effective,setEffective]=useState(""),[evidence,setEvidence]=useState(""),[reason,setReason]=useState("");
  const [preview,setPreview]=useState<SecurityRevisionPreview|null>(null),[confirmed,setConfirmed]=useState(false),[inFlight,setBusy]=useState(false),[error,setError]=useState("");
  const [unresolved,setUnresolved]=useState<SecurityRevisionPreview|null>(null);
  const busy=inFlight||Boolean(unresolved);
  const running=useRef(false);
  const [replacement,setReplacement]=useState<string|null>(null);
  const [selectedRevision,setSelectedRevision]=useState<number|null>(null);
  const currentIdentity=choices.find(value=>value.listing===listing);
  const selectionCurrent=Boolean(listing&&selectedRevision&&currentIdentity?.revision===selectedRevision);
  const sourceChanged=Boolean(listing&&currentIdentity&&selectedRevision!==currentIdentity.revision);
  const dirty=Boolean(listing||symbol||venue||currency||timezone||effective||evidence||reason||preview);
  useJournalDraft(dirty,busy,"证券修订草稿","holdings");
  useEffect(()=>{if(listing&&!choices.some(value=>value.listing===listing)&&!unresolved){setPreview(null);setConfirmed(false);setError("当前证券身份已不可用，输入保留；请核对来源后明确选择身份。")}},[securities,listing,unresolved]);
  const select=(id:string)=>{setListing(id);setPreview(null);setConfirmed(false);const value=choices.find(item=>item.listing===id);setSelectedRevision(value?.revision??null);setError("");setSymbol(value?.symbol??"");setVenue(value?.venue??"");setCurrency(value?.currency??"");setTimezone(value?.timezone??"");setEffective(value?localTime(Math.max(Date.now()-60_000,value.from_ms+1)):"")};
  const call=async(operation:Record<string,unknown>)=>{if(running.current)return;running.current=true;setBusy(true);setError("");try{return await request(operation)}catch(value){setError(String(value))}finally{running.current=false;setBusy(false)}};
  const prepare=async()=>{const at=new Date(effective).getTime();if(!Number.isFinite(at)){setError("请填写完整生效时间");return}const expected_revision=selectedRevision;if(!expected_revision){setError("证券身份版本缺失，请重新读取");return}if(!selectionCurrent){setError("证券身份版本已变化，输入保留；请重新选择身份并核对草稿。");return}const result=await call({action:"security_revision_prepare",draft:{listing,expected_revision,symbol,venue,currency,timezone,effective_ms:at,evidence,reason}}) as (LedgerResponse&{security_revision_preview?:SecurityRevisionPreview|null})|undefined;if(result?.security_revision_preview){setPreview(result.security_revision_preview);setConfirmed(false)}};
  async function recover(p=unresolved){if(!p||running.current)return;const query:FoundationQuery={kind:"security",token:p.token,listing:p.after.listing,revision:p.after.revision,proof:p.proof};const read=await call({action:"foundation_recover",query});try{const record=foundationRecord(read,query,p.owner);if(record===null){setUnresolved(null);setPreview(null);setConfirmed(false);setError("原预览已失效，完整历史确认该版本未保存；输入保留，请重新预览并审阅。");return}if(record.kind!=="security"||!p.publication_fingerprint||record.publication_fingerprint!==p.publication_fingerprint||!sameFundDraft(record.security,p.after))throw Error("完整证券历史未找到身份、版本与发布来源一致的本次修订；输入保留并继续锁定");setUnresolved(null);setPreview(null);setConfirmed(false);select("");setEvidence("");setReason("");setError("")}catch(value){setError(String(value))}}
  const finish=async(publish:boolean)=>{if(!preview||unresolved||running.current)return;if(publish&&!selectionCurrent){setError("证券身份版本已变化，预览和输入保留；请取消预览后重新选择身份。");return}const attempt=preview;if(publish)setUnresolved(attempt);const result=await call({action:"security_revision_finish",token:preview.token,publish,confirmed:publish&&confirmed});if(result){if(publish)await recover(attempt);else{setPreview(null);setConfirmed(false)}}};
  return <section className="security-revision-workspace workspace-form-layout" aria-label="证券代码与交易所变更"><details><summary>证券代码 / 交易所变更</summary>
    {unresolved&&<section role="alert" aria-label="证券修订保存结果核对"><p>证券修订 {unresolved.after.listing} · 版本 {unresolved.after.revision} 保存结果尚未核实；禁止重复发布或取消。</p><WorkspaceFormActions><button disabled={inFlight} onClick={()=>void recover()}>核对本次证券修订保存结果</button></WorkspaceFormActions></section>}
    {sourceChanged&&!unresolved&&<p role="alert">证券身份版本已变化，草稿保留；请先取消已有预览，再重新选择身份并核对变更。</p>}
    {replacement!==null&&<section role="alert" aria-label="证券草稿替换确认"><p>更换证券身份会替换本表单输入，请先核对未保存草稿。</p><WorkspaceFormActions><button type="button" onClick={()=>setReplacement(null)}>继续编辑当前证券草稿</button><button type="button" onClick={()=>{select(replacement);setEvidence("");setReason("");setReplacement(null)}}>丢弃证券草稿并更换身份</button></WorkspaceFormActions></section>}
    <details className="security-revision-basis"><summary>证券身份与账务边界</summary><p className="hint">只修订本人证券身份历史，不作为公司行动改账：不生成成交、现金、数量或成本变化。代码变更沿用原上市身份；交易所、币种或时区变化会在同一证券工具下建立新上市身份。</p></details>
    {readonly?<p role="status">恢复工作区仅供读取，不能创建证券身份变更预览。</p>:<fieldset disabled={busy||!!preview}><WorkspaceFormSection title="身份变更内容">
      <label>当前证券身份<select aria-label="当前证券身份" value={listing} onChange={event=>{if(dirty)setReplacement(event.target.value);else select(event.target.value)}}><option value="">请选择本人已确认映射</option>{choices.map(value=><option key={value.listing} value={value.listing}>{value.symbol} · {value.venue} · {value.currency} · {value.name}</option>)}</select></label>
      <label>新代码<input aria-label="新代码" maxLength={64} value={symbol} onChange={event=>setSymbol(event.target.value.toUpperCase())}/></label>
      <label>新市场代码 MIC<input aria-label="新市场代码 MIC" maxLength={4} value={venue} onChange={event=>setVenue(event.target.value.toUpperCase())}/></label>
      <label>新交易币种<input aria-label="新交易币种" maxLength={3} value={currency} onChange={event=>setCurrency(event.target.value.toUpperCase())}/></label>
      <MarketTimezoneSelect value={timezone} onChange={setTimezone}/>
      <label>变更生效时点<WorkspaceDateTimeField aria-label="变更生效时点" type="datetime-local" value={effective} onChange={event=>setEffective(event.target.value)}/></label>
      <label>变更依据<input aria-label="变更依据" maxLength={1000} value={evidence} onChange={event=>setEvidence(event.target.value)}/></label>
      <label>审阅理由<input aria-label="证券变更审阅理由" maxLength={1000} value={reason} onChange={event=>setReason(event.target.value)}/></label>
    </WorkspaceFormSection><p className="hint">生效时点按本机时区 {Intl.DateTimeFormat().resolvedOptions().timeZone} 解释；交易时区用于证券身份。</p><WorkspaceFormActions><button disabled={!selectionCurrent||!symbol||!/^[A-Z0-9]{4}$/.test(venue)||!/^[A-Z]{3}$/.test(currency)||!timezone||!effective||!evidence.trim()||!reason.trim()} onClick={()=>void prepare()}>生成身份变更预览</button></WorkspaceFormActions></fieldset>}
    {preview&&<div className="ledger-preview" aria-label="证券身份变更确认预览"><h3>确认预览 · 尚未写入</h3><p>{preview.change==="symbol"?"同一上市身份的代码历史修订":"同一证券工具的上市身份迁移"}</p><WorkspaceRecordFields rows={[["变更前",`${preview.before.symbol} · ${preview.before.venue} · ${preview.before.currency} · ${preview.before.timezone}`],["变更后",`${preview.after.symbol} · ${preview.after.venue} · ${preview.after.currency} · ${preview.after.timezone}`],["生效时点",new Date(preview.after.from_ms).toLocaleString("zh-CN",{hour12:false})]]}/><p className="hint">证券工具保持 {preview.before.instrument===preview.after.instrument?"不变":"异常，请取消"}；确认只发布版本化身份记录。</p><label className="review-check"><input type="checkbox" checked={confirmed} onChange={event=>setConfirmed(event.target.checked)}/>我已核对代码、MIC、币种、交易时区、生效时点与来源依据。</label><WorkspaceFormActions><button disabled={busy||!confirmed||!selectionCurrent} onClick={()=>void finish(true)}>确认发布身份版本</button><button className="secondary" disabled={busy} onClick={()=>void finish(false)}>取消预览</button></WorkspaceFormActions></div>}
    <FoundationHistory owner={owner} kind="security" securities={securities} request={request}/>
    {error&&<p className="error" role="alert">{error.replace(/^Error:\s*/,"")}</p>}
  </details></section>;
}
