import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import type {ReviewInput} from "./MarketReviewPanel";
import {TerminalReadView} from './TerminalReadView';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import './terminal-layout.css';
import {useJournalDraft} from './JournalDraftState';
import {useEffect,useState} from "react";
import {marketFileMetadata} from "./marketFileMetadata";
import {readTerminalAccount} from "./terminalRead";
import type {Account,Security,LedgerResponse} from "./Ledger";
type Market={quality:string;coverage:string;value:string|null;effective_ms:number|null;session_status:string|null;blocked:boolean;issues:string[];verified_external_source:boolean;records:{raw_sha256:string;request:{id:string;received_ms:number;source:{name:string}};issues:string[]}[]};
export type TerminalView={ledger:{as_of_ms:number;trades:unknown[];account:{id:string;label:string;currency:string};view:{cash:string}};positions:{evidence:ReviewInput[];security:{symbol:string;currency:string}|null;quantity:string;cost:string;market:Market|null;estimated_value:string|null;issue:string|null}[];capabilities:{kind:string;verification_status:string;time_coverage:string;formats:string[];fields:string[];allowed_operations:string[]}[]};
export function TerminalPanel({accounts,securities,readonly,request,accountId,accountBusy,onSelectAccount,revision}:{accounts:Account[];securities:Security[];readonly:boolean;request:(r:Record<string,unknown>)=>Promise<LedgerResponse>;accountId:string;accountBusy:boolean;onSelectAccount:(id:string)=>void;revision:number}){
 const [reading,setReading]=useState(false);
 const account=accounts.some(item=>item.id===accountId)?accountId:"";
 const [listing,setListing]=useState(""),[offset,setOffset]=useState("480"),[age,setAge]=useState("300"),[storedView,setView]=useState<TerminalView|null>(null),[viewAccount,setViewAccount]=useState(""),[viewRevision,setViewRevision]=useState(-1),[viewParams,setViewParams]=useState(""),[file,setFile]=useState<File|null>(null),[source,setSource]=useState(""),[date,setDate]=useState(""),[coverage,setCoverage]=useState("partial"),[kind,setKind]=useState("quote"),[from,setFrom]=useState(""),[to,setTo]=useState(""),[allowed,setAllowed]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState(""),[receipt,setReceipt]=useState("");
 useJournalDraft(!readonly&&Boolean(file||listing||source||date||from||to||allowed),false,'本地行情来源','holdings');
 const selectedTimezone=securities.find(item=>item.listing===listing)?.timezone??"";
 useEffect(()=>{
  setDate("");setFrom("");setTo("");
  if(!file||file.size>65536||!selectedTimezone)return;
  let current=true;
  void file.text().then(raw=>{
   const metadata=marketFileMetadata(raw,selectedTimezone);
   if(!current||!metadata)return;
   setDate(metadata.marketDate);setOffset(String(metadata.offsetMinutes));
   setFrom(String(metadata.effectiveMs));setTo(String(metadata.effectiveMs));setKind(metadata.kind);
  }).catch(()=>{});
  return()=>{current=false};
 },[file,listing,selectedTimezone]);
 const view=storedView&&viewAccount===account&&viewRevision===revision&&viewParams===`${offset}:${age}`?storedView:null;
 async function run(r:Record<string,unknown>,options:{retainReading?:boolean;applyTerminal?:boolean}={}){if(busy)return;setBusy(true);setError("");try{const requested=accounts.find(item=>item.id===r.account);if(r.action==="terminal"&&!requested)throw Error("请先选择当前账户");const v=r.action==="terminal"?await readTerminalAccount(()=>request(r),requested!):await request(r);if(v.terminal&&options.applyTerminal!==false){setView(v.terminal);setViewAccount(String(r.account??""));setViewRevision(revision);setViewParams(`${offset}:${age}`)}return v;}catch(e){if(!options.retainReading)setView(null);setError((e instanceof Error?e.message:String(e))+(options.retainReading?"；原结果和审阅草稿保留。":""))}finally{setBusy(false)}}
 return <section className="terminal-workspace workspace-form-layout" aria-label="统一账户与市场视图">
  <section className="terminal-surface" hidden={reading&&!!view}>
   <WorkspaceContentHeading title="账户持仓与行情" description="读取所选账户的原币持仓，查看行情质量与来源。" icon="holdings"/>
   <WorkspaceFormSection title="读取范围">
    <label>终端账户<select aria-label="终端账户" value={account} disabled={busy||accountBusy} onChange={e=>{onSelectAccount(e.target.value);setView(null)}}><option value="">请选择账户</option>{accounts.map(a=><option key={a.id} value={a.id}>{a.label} · {a.currency}</option>)}</select></label>
    <label>市场 UTC 偏移（分钟）<input aria-label="终端UTC偏移" value={offset} disabled={busy} onChange={e=>setOffset(e.target.value)}/></label>
    <label>行情最长可用秒数<input aria-label="行情最长可用秒数" value={age} disabled={busy} onChange={e=>setAge(e.target.value)}/></label>
   </WorkspaceFormSection>
   <WorkspaceFormActions><button type="button" disabled={busy||accountBusy||!account} onClick={()=>void run({action:"terminal",account,offset:Number(offset),max_age:Number(age)*1000})}>读取账户持仓与行情状态</button></WorkspaceFormActions>
   <p className="terminal-note">交易沿原文件预览与确认流程；行情归档不生成成交或调账。官方账户价值与购买力保持未知。</p>
  </section>
  {view&&viewAccount===account&&<TerminalReadView view={view} readonly={readonly} busy={busy} request={operation=>run(operation,{retainReading:true})} refresh={preserveReading=>run({action:"terminal",account,offset:Number(offset),max_age:Number(age)*1000},{retainReading:true,applyTerminal:!preserveReading})} onReadingChange={setReading}/>}
  {!readonly&&<section className="terminal-surface" hidden={reading&&!!view}>
   <WorkspaceContentHeading title="归档行情来源" description="选择本地文件，核对证券、时间范围和使用权限后归档。" icon="file"/>
   <details className="terminal-provenance"><WorkspaceDisclosureSummary>选择本地行情证据文件</WorkspaceDisclosureSummary>
    <WorkspaceFormSection title="文件与证券">
     <label>行情证券<select aria-label="行情证券" value={listing} onChange={e=>setListing(e.target.value)} disabled={busy}><option value="">请按持仓明确选择证券</option>{securities.map(s=><option key={s.listing} value={s.listing}>{s.symbol} · {s.currency} · {s.venue} · {s.timezone}</option>)}</select></label>
     <label>文件类型<select aria-label="文件类型" value={kind} onChange={e=>setKind(e.target.value)} disabled={busy}><option value="quote">价格</option><option value="session">市场状态</option></select></label>
     <label>本地文件<input aria-label="本地行情JSON" type="file" accept=".json" disabled={busy} onChange={e=>setFile(e.target.files?.[0]??null)}/></label>
     <label>行情来源名称<input aria-label="行情来源名称" value={source} onChange={e=>setSource(e.target.value)} disabled={busy}/></label>
    </WorkspaceFormSection>
    <WorkspaceFormSection title="时间与覆盖范围">
     <label>市场日期<WorkspaceDateTimeField aria-label="行情市场日期" type="date" value={date} onChange={e=>setDate(e.target.value)} disabled={busy}/></label>
     <label>覆盖起始 UTC 毫秒<input aria-label="行情覆盖起始" value={from} onChange={e=>setFrom(e.target.value)} disabled={busy}/></label>
     <label>覆盖结束 UTC 毫秒<input aria-label="行情覆盖结束" value={to} onChange={e=>setTo(e.target.value)} disabled={busy}/></label>
     <label>覆盖程度<select aria-label="行情覆盖程度" value={coverage} onChange={e=>setCoverage(e.target.value)} disabled={busy}><option value="partial">部分</option><option value="complete">完整（本人声明）</option><option value="unknown">未知</option></select></label>
    </WorkspaceFormSection>
    <WorkspaceFormActions className="terminal-archive-actions"><label><input type="checkbox" checked={allowed} onChange={e=>setAllowed(e.target.checked)} disabled={busy}/>确认有本地存储和展示权限，不表示官方来源已验证</label>
     <button type="button" disabled={busy||!listing||!allowed||!file||!source.trim()||!date||!from||!to} onClick={async()=>{if(!file||!listing)return;if(file.size>65536){setError("行情文件上限64KiB");return;}const r=await run({action:"market_file",listing,offset:Number(offset),market_date:date,source:{name:source,version:"local-file-v1",kind,permission:"local_use_declared",allows_cache:true,allows_display:true,coverage,from_ms:Number(from),to_ms:Number(to),delay_ms:null},raw:Array.from(new Uint8Array(await file.arrayBuffer()))});if(r?.market_record){setView(null);setReceipt(`已归档 ${r.market_record.raw_sha256}；${r.market_record.issues.length?"失败证据："+r.market_record.issues.join(" / "):"可读取状态；金融账本未写入"}`)}}}>归档行情文件并保留原始证据</button>
    </WorkspaceFormActions>
    <details className="terminal-provenance"><WorkspaceDisclosureSummary>支持的文件与格式</WorkspaceDisclosureSummary><p className="terminal-note">接受本地 JSON 文件，不是供应商官方响应。价格文件包含 kind、effective_ms（UTC 毫秒）、price（十进制字符串）、status、interval；市场状态文件使用 kind=session。无效文件仍保留失败证据，不能视为没有行情。</p></details>
   </details>
  </section>}
  {receipt&&<details className="terminal-surface terminal-provenance" open><WorkspaceDisclosureSummary>行情归档回执</WorkspaceDisclosureSummary><p className="terminal-note" role="status">{receipt}</p></details>}
  {error&&<p className="terminal-note" role="alert">{error}</p>}{busy&&<p className="terminal-note" role="status">正在读取或验证行情…</p>}
 </section>;
}
