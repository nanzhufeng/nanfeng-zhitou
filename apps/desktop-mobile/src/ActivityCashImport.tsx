import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './activity-cash-layout.css';
import {useEffect,useRef,useState} from "react";
import type {Account,LedgerResponse} from "./Ledger";
import type {FileSummary} from "./FileFlow";
import {sourceCutoffMillis} from "./reportingUtc";

type Preview={token:string;file_id:string;raw_sha256:string;source_line:number;source_account:string;source_report_date:string;account:string;currency:string;settlement_date:string;description:string;amount:string;effective_ms:number;offset_minutes:number;mapping_evidence:string;before_cash:string;projected_cash:string;possible_duplicate_events:string[]};
type ReversalReceipt={event_id:string;reason:string;recorded_ms:number};
type Receipt={event_id:string;file_id:string;raw_sha256:string;source_line:number;source_account:string;account:string;currency:string;settlement_date:string;amount:string;effective_ms:number;offset_minutes:number;mapping_evidence:string;distinct_reason:string;recorded_ms:number;reversed:boolean;reversal?:ReversalReceipt|null};
type Response=LedgerResponse&{activity_cash_import_preview?:Preview|null;activity_cash_import_receipt?:Receipt|null;activity_cash_import_cancelled?:string|null};
export type ActivityCashDraftState={dirty:boolean;uncertain:boolean;token:string|null;cancelAction?:"activity_cash_import_cancel"|"cancel"};

export function ActivityCashImport({file,accounts,revision,request,onDraftStateChange,initialLine=0}:{file:FileSummary;accounts:Account[];revision:number;request:(operation:Record<string,unknown>)=>Promise<LedgerResponse>;onDraftStateChange?:(state:ActivityCashDraftState)=>void;initialLine?:number}){
 const rows=file.document.activity_cash_flows??[];
 const [line,setLine]=useState(initialLine),[account,setAccount]=useState<string|null>(null),[localTime,setLocalTime]=useState(""),[offset,setOffset]=useState(""),[evidence,setEvidence]=useState("");
 const row=rows.find(item=>item.line===line);
 const [owner,setOwner]=useState<{fileId:string;rawSha256:string;source:string;currency:string;account:string|null;error:string}|null>(null);
 const [distinctReason,setDistinctReason]=useState(""),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[uncertain,setUncertain]=useState(false);
 const [preview,setPreview]=useState<Preview|null>(null),[receipt,setReceipt]=useState<Receipt|null>(null),[error,setError]=useState(""),[message,setMessage]=useState("");
 const [correctionReason,setCorrectionReason]=useState(""),[correctionPreview,setCorrectionPreview]=useState<{token:string;projectedCash:string}|null>(null),[correctionConfirmed,setCorrectionConfirmed]=useState(false),[correctionUncertain,setCorrectionUncertain]=useState(false);
 const intent=useRef(0),alive=useRef(true),confirmInFlight=useRef(false),correctionInFlight=useRef(false);
 useEffect(()=>{alive.current=true;return()=>{alive.current=false;intent.current++}},[]);
 useEffect(()=>{if(!confirmInFlight.current&&!uncertain&&!correctionInFlight.current&&!correctionUncertain){intent.current++;setPreview(null);setConfirmed(false)}},[revision]);
 useEffect(()=>{
  const source=file.activity_source_account,currency=row?.currency;
  setOwner(null);
  if(!source||!currency)return;
  let current=true;
  void request({action:"activity_cash_mapping",source_account:source,currency}).then(response=>{
   if(!current)return;
   const mapping=(response as LedgerResponse&{activity_cash_mapping?:{source_account:string;currency:string;account:string|null}}).activity_cash_mapping;
   if(!mapping||mapping.source_account!==source||mapping.currency!==currency){setOwner({fileId:file.id,rawSha256:file.raw_sha256,source,currency,account:null,error:"来源账户归属回执不匹配；提交时仍由账本核验。"});return}
   if(mapping.account&&!accounts.some(item=>item.id===mapping.account&&item.currency===currency)){setOwner({fileId:file.id,rawSha256:file.raw_sha256,source,currency,account:null,error:"已确认归属账户不在当前同币种账户中；请核对账本。"});return}
   setOwner({fileId:file.id,rawSha256:file.raw_sha256,source,currency,account:mapping.account,error:""});
  }).catch(()=>{if(current)setOwner({fileId:file.id,rawSha256:file.raw_sha256,source,currency,account:null,error:"暂未读到已确认归属；可手动选择，提交时仍由账本核验。"})});
  return()=>{current=false};
 },[file.id,file.raw_sha256,file.activity_source_account,row?.currency,revision]);
 const unresolved=uncertain||confirmInFlight.current||correctionUncertain||correctionInFlight.current;
 const sourceLocked=busy||unresolved||!!correctionPreview;
 const draftDirty=Boolean((!receipt&&(line!==initialLine||account||localTime||offset||evidence.trim()||preview||unresolved))||correctionReason.trim()||correctionPreview||correctionUncertain);
 useEffect(()=>{onDraftStateChange?.({dirty:draftDirty,uncertain:unresolved,token:correctionPreview?.token??preview?.token??null,cancelAction:correctionPreview?"cancel":"activity_cash_import_cancel"})},[draftDirty,unresolved,preview?.token,correctionPreview?.token,onDraftStateChange]);
 const confirmedOwner=owner?.fileId===file.id&&owner?.rawSha256===file.raw_sha256&&owner?.source===file.activity_source_account&&owner?.currency===row?.currency?owner:null;
 const selected=accounts.find(item=>item.id===(account??confirmedOwner?.account??""));
 const minutes=offset===""?null:Number(offset);
 const instant=minutes===null?null:sourceCutoffMillis(localTime,minutes);
 const valid=!!row&&!!selected&&selected.currency===row.currency&&instant!==null&&localTime.startsWith(row.settlement_date)&&!!evidence.trim();
 function changed(){intent.current++;setPreview(null);setReceipt(null);setConfirmed(false);setUncertain(false);setCorrectionPreview(null);setCorrectionReason("");setCorrectionConfirmed(false);setCorrectionUncertain(false);setError("");setMessage("");setDistinctReason("")}
 function matchesPreview(value:Preview|undefined|null,sourceLine:number,accountId:string,time:number,utcOffset:number,mapping:string):value is Preview{
  return !!value&&value.file_id===file.id&&value.raw_sha256===file.raw_sha256&&value.source_line===sourceLine&&value.account===accountId&&value.currency===row?.currency&&value.settlement_date===row.settlement_date&&value.effective_ms===time&&value.offset_minutes===utcOffset&&value.mapping_evidence===mapping&&!!value.source_account&&Array.isArray(value.possible_duplicate_events);
 }
 function matchesReceipt(value:Receipt|undefined|null,sourceLine:number):value is Receipt{
  return !!value&&value.file_id===file.id&&value.raw_sha256===file.raw_sha256&&value.source_line===sourceLine&&value.currency===row?.currency&&value.settlement_date===row.settlement_date&&!!value.event_id&&!!value.source_account&&(!file.activity_source_account||value.source_account===file.activity_source_account)&&accounts.some(item=>item.id===value.account&&item.currency===value.currency)&&typeof value.amount==="string"&&Number.isFinite(value.effective_ms)&&Number.isFinite(value.recorded_ms)&&Number.isInteger(value.offset_minutes)&&typeof value.mapping_evidence==="string"&&typeof value.distinct_reason==="string"&&typeof value.reversed==="boolean"&&(
   value.reversed?!!value.reversal?.event_id&&!!value.reversal.reason&&Number.isFinite(value.reversal.recorded_ms):value.reversal==null);
 }
 function matchesConfirmedPreview(value:Receipt,review:Preview){return value.event_id===review.token&&value.account===review.account&&value.source_account===review.source_account&&value.amount===review.amount&&value.effective_ms===review.effective_ms&&value.offset_minutes===review.offset_minutes&&value.mapping_evidence===review.mapping_evidence&&value.distinct_reason===distinctReason.trim()}
 async function prepare(){
  if(!valid||!row||!selected||instant===null||minutes===null||busy)return;
  const current=++intent.current,sourceLine=row.line,accountId=selected.id,time=instant,utcOffset=minutes,mapping=evidence.trim();
  setBusy(true);setError("");setMessage("");setPreview(null);setReceipt(null);setConfirmed(false);
  try{
   const response=await request({action:"activity_cash_import_preview",file_id:file.id,source_line:sourceLine,account:accountId,effective_ms:time,offset_minutes:utcOffset,mapping_evidence:mapping}) as Response;
   if(!alive.current||current!==intent.current)return;
   if(!matchesPreview(response.activity_cash_import_preview,sourceLine,accountId,time,utcOffset,mapping)){setError("存取款预览与当前原文行、账户或时点不匹配，未进入确认。");return}
   setPreview(response.activity_cash_import_preview);
  }catch(caught){if(alive.current&&current===intent.current)setError(String(caught))}finally{if(alive.current)setBusy(false)}
 }
 async function confirm(){
  if(!preview||!confirmed||busy||uncertain||preview.possible_duplicate_events.length>0&&!distinctReason.trim())return;
  const current=++intent.current,review=preview;
  confirmInFlight.current=true;setBusy(true);setError("");setMessage("");
  try{
   const response=await request({action:"activity_cash_import_confirm",token:review.token,distinct_reason:distinctReason.trim()}) as Response;
   if(!alive.current||current!==intent.current)return;
   const saved=response.activity_cash_import_receipt;
   if(!matchesReceipt(saved,review.source_line)||!matchesConfirmedPreview(saved,review)){
    setUncertain(true);setError("确认结果不确定：回执与当前预览不匹配。请读取原回执，勿重复提交。");return;
   }
   setReceipt(saved);setPreview(null);setConfirmed(false);setUncertain(false);
  }catch(caught){if(alive.current&&current===intent.current){setUncertain(true);setError(`确认结果不确定：${String(caught)}。请先读取原回执，勿重复提交。`)}}
  finally{confirmInFlight.current=false;if(alive.current)setBusy(false)}
 }
 async function readReceipt(){
  if(!row||busy)return;
  const current=++intent.current,sourceLine=row.line;setBusy(true);setError("");setMessage("");
  try{
   const response=await request({action:"activity_cash_import_receipt",file_id:file.id,source_line:sourceLine}) as Response;
   if(!alive.current||current!==intent.current)return;
   const saved=response.activity_cash_import_receipt;
   if(saved===undefined){setError("未取得明确的原文行回执结果；请继续核对，勿重复提交。");return}
   if(saved!==null&&(!matchesReceipt(saved,sourceLine)||(uncertain&&preview&&!matchesConfirmedPreview(saved,preview)))){setError("原回执与当前归档行或原确认请求不匹配，未展示结果。");return}
   if(saved){
    if(correctionUncertain&&!saved.reversed){setError("尚未找到已冲销的原回执；不要重复确认，请先核对当前账本。 ");return}
    setReceipt(saved);setPreview(null);setConfirmed(false);setUncertain(false);setAccount(saved.account);
    if(saved.reversed){setCorrectionPreview(null);setCorrectionReason("");setCorrectionConfirmed(false);setCorrectionUncertain(false)}
   }
   else{setReceipt(null);setPreview(null);setConfirmed(false);setUncertain(false);setMessage("该原文行没有入账回执；可以重新生成预览，不会自动重试写账。")}
  }catch(caught){if(alive.current&&current===intent.current)setError(String(caught))}finally{if(alive.current)setBusy(false)}
 }
 async function cancel(){if(!preview||busy||uncertain)return;const current=++intent.current,token=preview.token;setBusy(true);setError("");try{const response=await request({action:"activity_cash_import_cancel",token}) as Response;if(alive.current&&current===intent.current){if(response.activity_cash_import_cancelled!==token){setError("取消回执与当前存取款预览不匹配；候选保留，请继续核对。");return}setPreview(null);setConfirmed(false);setUncertain(false)}}catch(caught){if(alive.current&&current===intent.current)setError(String(caught))}finally{if(alive.current)setBusy(false)}}
 async function prepareCorrection(){
  if(!receipt||receipt.reversed||!correctionReason.trim()||busy||unresolved)return;
  const current=++intent.current,target=receipt,reason=correctionReason.trim();setBusy(true);setError("");setCorrectionPreview(null);setCorrectionConfirmed(false);
  try{
   const response=await request({action:"preview",input:{kind:"reverse_activity_cash",account:target.account,file_id:target.file_id,source_line:target.source_line,target:target.event_id,evidence:reason}}) as Response;
   if(!alive.current||current!==intent.current)return;
   const candidate=response.preview,input=candidate?.input;
   if(!candidate||!candidate.token||!input||input.kind!=="reverse_activity_cash"||input.account!==target.account||input.file_id!==target.file_id||input.source_line!==target.source_line||input.target!==target.event_id||input.evidence!==reason||candidate.result.account.id!==target.account){setError("冲销预览与当前原文行或原事件不匹配，未进入确认。");return}
   setCorrectionPreview({token:candidate.token,projectedCash:candidate.result.view.cash});
  }catch(caught){if(alive.current&&current===intent.current)setError(String(caught))}finally{if(alive.current)setBusy(false)}
 }
 async function confirmCorrection(){
  if(!receipt||!correctionPreview||!correctionConfirmed||busy||unresolved)return;
  const current=++intent.current,target=receipt,token=correctionPreview.token,reason=correctionReason.trim();
  correctionInFlight.current=true;setBusy(true);setError("");setCorrectionUncertain(true);
  try{
   const response=await request({action:"confirm",token}) as Response;
   if(!alive.current||current!==intent.current)return;
   if(response.snapshot?.account.id!==target.account){setError("冲销确认未返回原账户账本；请先读取原文行回执。");return}
   const reread=await request({action:"activity_cash_import_receipt",file_id:target.file_id,source_line:target.source_line}) as Response;
   if(!alive.current||current!==intent.current)return;
   if(!matchesReceipt(reread.activity_cash_import_receipt,target.source_line)||reread.activity_cash_import_receipt.event_id!==target.event_id||reread.activity_cash_import_receipt.reversal?.event_id!==token||reread.activity_cash_import_receipt.reversal.reason!==reason){setError("冲销结果尚未由原文行回执证实；不要重复提交。");return}
   setReceipt(reread.activity_cash_import_receipt);setCorrectionPreview(null);setCorrectionReason("");setCorrectionConfirmed(false);setCorrectionUncertain(false);
  }catch(caught){if(alive.current&&current===intent.current)setError(`冲销结果不确定：${String(caught)}。请读取原文行回执，勿重复提交。`)}
  finally{correctionInFlight.current=false;if(alive.current)setBusy(false)}
 }
 async function cancelCorrection(){if(!correctionPreview||busy||correctionUncertain)return;const current=++intent.current;setBusy(true);setError("");try{await request({action:"cancel",token:correctionPreview.token});if(alive.current&&current===intent.current){setCorrectionPreview(null);setCorrectionConfirmed(false)}}catch(caught){if(alive.current&&current===intent.current)setError(String(caught))}finally{if(alive.current)setBusy(false)}}
 return <section aria-label="活动报表存取款确认" className="ledger-receipt activity-cash-workspace workspace-form-layout">
  <h4>存取款明细 · 单笔审阅</h4><details className="activity-cash-help"><summary>入账范围与时间口径</summary><p className="hint">原文结算日期不是精确 UTC 时刻。请先核对来源账户、本地同币种账户及实际当地时点。候选预览不写账；只有本人核对后确认才追加一笔不可变现金事件。跨文件相似记录不自动合并。</p></details>
  <WorkspaceFormSection title="来源与时点">
   <label>原文来源行<select aria-label="存取款来源行" value={line} disabled={sourceLocked} onChange={event=>{changed();setLine(Number(event.target.value));setAccount(null)}}><option value={0}>请选择</option>{rows.map(item=><option key={item.line} value={item.line}>原文行 {item.line} · {item.settlement_date} · {item.currency} {item.amount}</option>)}</select></label>
   <label>对应本地账户<select aria-label="存取款本地账户" value={account??confirmedOwner?.account??""} disabled={sourceLocked||!row} onChange={event=>{changed();setAccount(event.target.value)}}><option value="">请选择</option>{accounts.filter(item=>item.currency===row?.currency).map(item=><option key={item.id} value={item.id}>{item.label} · {item.currency}</option>)}</select></label>
   <label>来源当地实际时点<WorkspaceDateTimeField aria-label="存取款来源当地时点" type="datetime-local" step="1" value={localTime} disabled={sourceLocked} onChange={event=>{changed();setLocalTime(event.target.value)}}/></label>
   <label>来源 UTC 偏移（分钟）<input aria-label="存取款 UTC 偏移" type="number" min="-840" max="840" value={offset} disabled={sourceLocked} onChange={event=>{changed();setOffset(event.target.value)}}/></label>
   <label>来源账户与本地账户映射依据<input aria-label="存取款映射依据" maxLength={2048} value={evidence} disabled={sourceLocked} onChange={event=>{changed();setEvidence(event.target.value)}}/></label>
  </WorkspaceFormSection>
  {confirmedOwner?.account&&<p className="hint">已由同源成交或现金确认归属本地账户 {accounts.find(item=>item.id===confirmedOwner.account)?.label??confirmedOwner.account}；仍须本人核对来源行、时点和金额。</p>}{confirmedOwner?.error&&<p role="status">{confirmedOwner.error}</p>}
  {row&&<details className="activity-cash-source"><summary>原文来源与金额</summary>{row&&<p className="hint">原文行 {row.line} · {row.settlement_date} · {row.currency} {row.amount} · {row.description}；原文 SHA-256 {file.raw_sha256}</p>}</details>}
  <WorkspaceFormActions><button type="button" disabled={busy||!valid||!!preview||!!receipt||unresolved} onClick={()=>void prepare()}>生成存取款预览</button>
  {row&&<button type="button" className="secondary" disabled={busy} onClick={()=>void readReceipt()}>读取原文行入账回执</button>}</WorkspaceFormActions>
  {preview&&<div aria-label="存取款确认预览"><p role="status">来源账户 {preview.source_account} · 原文行 {preview.source_line}。候选变化尚未写入。</p><WorkspaceRecordFields metrics rows={[["当前现金",`${preview.before_cash} ${preview.currency}`],["确认后现金",`${preview.projected_cash} ${preview.currency}`],["本笔金额",`${preview.amount} ${preview.currency}`],["来源结算日",preview.settlement_date]]}/><details><summary>来源账户与时间解释</summary><p role="status">来源账户 {preview.source_account} · 原文行 {preview.source_line} · 本地 {preview.before_cash} → {preview.projected_cash} {preview.currency} · 来源当地结算日 {preview.settlement_date} · 本人解释 UTC {new Date(preview.effective_ms).toISOString()}。这是当前账本候选变化，尚未写入。</p></details>{preview.possible_duplicate_events.length>0&&<><p role="alert">发现 {preview.possible_duplicate_events.length} 条同账户、同当地日期、同金额的可能重复现金记录：{preview.possible_duplicate_events.join("、")}。合法独立记录仍可确认，但必须写明理由。</p><label>确属独立一笔的依据<input aria-label="存取款独立理由" value={distinctReason} disabled={busy} onChange={event=>setDistinctReason(event.target.value)}/></label></>}<label className="review-check"><input aria-label="确认存取款来源与现金变化" type="checkbox" checked={confirmed} disabled={busy||uncertain} onChange={event=>setConfirmed(event.target.checked)}/>我已核对来源账户、结算日期、时区、金额、可能重复及本地现金变化</label><WorkspaceFormActions><button type="button" disabled={busy||uncertain||!confirmed||preview.possible_duplicate_events.length>0&&!distinctReason.trim()} onClick={()=>void confirm()}>确认单笔现金入账</button><button type="button" className="secondary" disabled={busy||uncertain} onClick={()=>void cancel()}>取消存取款预览</button></WorkspaceFormActions></div>}
  {receipt&&<><p role="status">{receipt.reversed?"已冲销，原记录保留":`已追加 ${receipt.amount} ${receipt.currency}`} · 原文行 {receipt.source_line}。本机人工确认记录。</p><details className="activity-cash-receipt-source"><summary>原回执与冲销依据</summary><p role="status">原回执 {receipt.event_id} · 原文行 {receipt.source_line} {receipt.reversed?"已冲销，原记录保留":`已追加 ${receipt.amount} ${receipt.currency}`}，记录时间 {new Date(receipt.recorded_ms).toISOString()}。这只证明本地人工确认，不证明券商外部认证或当前余额仍相符。</p>{receipt.reversal&&<p role="status">冲销事件 {receipt.reversal.event_id} · 理由 {receipt.reversal.reason} · 记录时间 {new Date(receipt.reversal.recorded_ms).toISOString()}。冲销只改变当前重建结果，不改写原始来源。</p>}</details>{!receipt.reversed&&<div aria-label="活动报表现金冲销" className="ledger-receipt"><h4>纠正已确认的导入现金</h4><p className="hint">仅冲销这份归档的这条已确认现金，不修改原文或原回执；同一原文行不得自动重新入账。请先核对账户、原事件和后续现金影响。</p><label>冲销理由<input aria-label="活动现金冲销理由" value={correctionReason} disabled={busy||correctionUncertain} onChange={event=>{setCorrectionReason(event.target.value);setCorrectionPreview(null);setCorrectionConfirmed(false)}}/></label><button type="button" disabled={busy||unresolved||!correctionReason.trim()||!!correctionPreview} onClick={()=>void prepareCorrection()}>预览导入现金冲销</button>{correctionPreview&&<div aria-label="活动现金冲销预览"><p role="status">原事件 {receipt.event_id} · 当前账户冲销后的现金 {correctionPreview.projectedCash} {receipt.currency}；尚未写入。原始来源继续保留。</p><label className="review-check"><input type="checkbox" aria-label="确认活动现金冲销" checked={correctionConfirmed} disabled={busy||correctionUncertain} onChange={event=>setCorrectionConfirmed(event.target.checked)}/>我已核对原文行、原事件、账户与冲销后的现金</label><WorkspaceFormActions><button type="button" disabled={busy||correctionUncertain||!correctionConfirmed} onClick={()=>void confirmCorrection()}>确认冲销导入现金</button><button type="button" className="secondary" disabled={busy||correctionUncertain} onClick={()=>void cancelCorrection()}>取消导入现金冲销预览</button></WorkspaceFormActions></div>}</div>}</>}
  {message&&<p role="status">{message}</p>}{error&&<p role="alert">{error}</p>}
 </section>;
}
