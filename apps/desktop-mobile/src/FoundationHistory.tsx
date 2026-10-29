import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './foundation-history-layout.css';
import {useRef,useState} from "react";
import type {LedgerResponse,Security} from "./Ledger";

export function SavedFoundationRecord({label,record,basis}:{label:string;record:unknown;basis?:string}){
 return <details aria-label={label}><summary>{label}</summary>{basis&&<p className="ocr-text">来源依据：{basis}</p>}<p className="hint">以下为当前身份正常读取的完整已保存字段，保留原记录与时间口径。</p><pre className="ocr-text">{JSON.stringify(record,null,2)}</pre></details>;
}
type HistoryResponse=LedgerResponse&{
 security_history?:{owner:string;listing:string;instrument:{id:string};versions:{id:string;instrument:string;revision:number;reason:string}[];evidence:{id:string;raw:number[]}[]};
 fx_archive_history?:{owner:string;since_ms:number;records:{context:{id:string;owner:string;confirmed_by:string};observation:{base_currency:string;quote_currency:string};raw:string;raw_sha256:string;reason:string}[]};
};
export function FoundationHistory({kind,owner,securities=[],request}:{kind:"security"|"fx";owner?:string;securities?:Security[];request:(value:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const [listing,setListing]=useState(""),[since,setSince]=useState(""),[result,setResult]=useState<HistoryResponse|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState("");
 const running=useRef(false);
 const load=async()=>{
  if(running.current)return;running.current=true;setBusy(true);setError("");setResult(null);
  try{
   if(!owner)throw Error("当前身份尚未核实，不能读取个人历史");
   const since_ms=since?new Date(since+"Z").getTime():0;
   if(kind==="fx"&&!Number.isSafeInteger(since_ms))throw Error("请填写有效的UTC历史起点");
   const r=await request(kind==="security"?{action:"security_history",listing}:{action:"fx_archive_history",since_ms}) as HistoryResponse;
   if(kind==="security"){
    const history=r.security_history;
    if(history?.owner!==owner||history.listing!==listing||!history.versions.some(v=>v.id===listing)||history.versions.some(v=>v.instrument!==history.instrument.id))throw Error("证券历史身份或完整版本未返回");
   }else{
    const history=r.fx_archive_history;
    if(history?.owner!==owner||history.since_ms!==since_ms||history.records.some(v=>v.context.owner!==owner||v.context.confirmed_by!==owner))throw Error("FX历史身份或查询范围不一致");
   }
   setResult(r);
  }catch(value){setError(String(value))}finally{running.current=false;setBusy(false)}
 };
 return <details className="foundation-history workspace-form-layout" aria-label={kind==="security"?"证券完整身份历史":"汇率完整归档历史"}><summary>{kind==="security"?"证券完整身份历史":"汇率完整归档历史"}</summary><p>只读已确认来源，最多256条；超限会明确报错，不将截断结果当作完整历史。</p><WorkspaceFormSection title="历史读取范围">{kind==="security"?<label>历史证券身份<select aria-label="历史证券身份" value={listing} disabled={busy} onChange={e=>{setListing(e.target.value);setResult(null)}}><option value="">请选择本人证券</option>{securities.filter(v=>v.editable).map(v=><option key={v.listing} value={v.listing}>{v.symbol} · {v.venue} · {v.name}</option>)}</select></label>:<label>归档历史起点（UTC，可留空）<WorkspaceDateTimeField aria-label="FX归档历史起点" type="datetime-local" disabled={busy} value={since} onChange={e=>{setSince(e.target.value);setResult(null)}}/></label>}</WorkspaceFormSection><WorkspaceFormActions><button className="secondary" disabled={busy||kind==="security"&&!listing} onClick={()=>void load()}>{kind==="security"?"读取证券完整历史":"读取汇率完整归档历史"}</button></WorkspaceFormActions>
 {result?.security_history&&<><p>已保存身份版本 {result.security_history.versions.length} 条</p><div className="foundation-security-versions foundation-history-records">{result.security_history.versions.map(version=><article key={`${version.id}:${version.revision}`}><h4>身份版本 {version.revision}</h4><p>{version.reason||"未提供变更理由"}</p><details><summary>原身份标识</summary><p>上市身份 {version.id}</p><p>证券工具 {version.instrument}</p></details></article>)}</div><SavedFoundationRecord label="完整证券身份与发布来源" record={result.security_history}/></>}
 {result?.fx_archive_history&&<><p>已保存汇率归档 {result.fx_archive_history.records.length} 条</p><div className="foundation-fx-versions foundation-history-records">{result.fx_archive_history.records.map((record,index)=><article key={record.context.id}><h4>汇率归档 {index+1} · {record.observation.base_currency}/{record.observation.quote_currency}</h4><p>{record.reason}</p><SavedFoundationRecord label="完整汇率归档记录" record={record}/></article>)}</div></>}
 {error&&<p role="alert">{error.replace(/^Error:\s*/,"")}</p>}</details>;
}
