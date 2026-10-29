import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {formatWorkspaceTime} from './workspaceTime';
import './market-evidence-review.css';
import {useEffect,useState} from "react";import type{LedgerResponse}from "./Ledger";
import {useJournalDraft} from './JournalDraftState';
export type MarketDecision={id:string;input_id:string;raw_sha256:string;choice:"exclude"|"keep";reason:string;recorded_ms:number;confirmed_by:string;previous:string|null};
export type ReviewInput={input:{request:{id:string;source:{name:string}};raw:number[];raw_sha256:string;issues:string[]};decisions:MarketDecision[];excluded:boolean};
export type MarketReviewPreview={decision:MarketDecision;input:ReviewInput["input"]};
export function MarketReviewPanel({evidence,readonly,busy,request,refresh}:{evidence:ReviewInput;readonly:boolean;busy:boolean;request:(r:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;refresh:(preserveReading?:boolean)=>Promise<unknown>}){
 const [reason,setReason]=useState(""),[preview,setPreview]=useState<MarketReviewPreview|null>(null),[accepted,setAccepted]=useState(false),[message,setMessage]=useState("");
 const [uncertain,setUncertain]=useState(false);
 useJournalDraft(Boolean(reason||preview||accepted)||uncertain,uncertain,'市场证据审阅','holdings');
 const matches=(decision:MarketDecision,expected:MarketDecision)=>Object.entries(expected).every(([key,value])=>decision[key as keyof MarketDecision]===value);
 function clearConfirmed(){setUncertain(false);setPreview(null);setAccepted(false);setReason('');setMessage('本次精确市场证据决定已读回，原文与历史保留。')}
 useEffect(()=>{if(uncertain&&preview){const rows=evidence.decisions.filter(d=>d.id===preview.decision.id);if(rows.length===1&&matches(rows[0],preview.decision))clearConfirmed()}},[evidence,uncertain,preview]);
 async function confirm(){if(!preview||uncertain)return;setUncertain(true);try{const r=await request({action:'market_review_confirm',token:preview.decision.id});if(r?.market_decision&&matches(r.market_decision,preview.decision)){clearConfirmed();await refresh()}else setMessage('市场证据决定结果待核对，原预览保留；勿重复确认。')}catch(error){setMessage(`市场证据决定结果待核对：${String(error)}；原预览保留，勿重复确认。`)}}
 async function reconcile(){
  if(!uncertain||!preview||busy)return;
  try{
   const response=await refresh(true) as LedgerResponse|undefined;
   const matchesInput=(input:ReviewInput['input'])=>input.request.id===preview.input.request.id&&input.raw_sha256===preview.input.raw_sha256&&input.raw.length===preview.input.raw.length&&input.raw.every((byte,index)=>byte===preview.input.raw[index]);
   const rows=response?.terminal?.positions.flatMap(position=>position.evidence??[]).filter(row=>matchesInput(row.input)).flatMap(row=>row.decisions).filter(decision=>decision.id===preview.decision.id)??[];
   if(rows.length===1&&matches(rows[0],preview.decision)){clearConfirmed();await refresh()}
   else setMessage('尚未读回本次精确证据决定，原预览与原因保留；请勿重复确认。');
  }catch(error){setMessage(`本次证据决定仍待核对，原预览与原因保留。${error instanceof Error?error.message:String(error)}`)}
 }
 async function prepare(choice:"exclude"|"keep"){setMessage("");const r=await request({action:"market_review_prepare",input_id:evidence.input.request.id,raw_sha256:evidence.input.raw_sha256,choice,reason});setPreview(r?.market_review_preview??null);setAccepted(false)}
 return <details className="market-evidence-review workspace-form-layout" aria-label={"证据审阅 "+evidence.input.request.id}>
  <WorkspaceDisclosureSummary>{evidence.input.issues.length?"失败证据":"行情证据"} · {evidence.excluded?"已明确排除，原文保留":"保留参与查询"}</WorkspaceDisclosureSummary>
  <div className="market-evidence-content">
   <WorkspaceRecordFields rows={[["来源",evidence.input.request.source.name],["原始问题",evidence.input.issues.join(" / ")||"未报告解析问题"]]}/>
   <details className="market-evidence-reference"><WorkspaceDisclosureSummary>精确来源与原文</WorkspaceDisclosureSummary>
    <WorkspaceRecordFields rows={[["输入标识",evidence.input.request.id],["原始校验值",evidence.input.raw_sha256]]}/>
    <details className="market-evidence-reference"><WorkspaceDisclosureSummary>查看保留原文</WorkspaceDisclosureSummary><pre>{new TextDecoder().decode(new Uint8Array(evidence.input.raw))}</pre></details>
   </details>
   {evidence.decisions.length>0&&<details className="market-evidence-reference"><WorkspaceDisclosureSummary>审阅历史 · {evidence.decisions.length} 条</WorkspaceDisclosureSummary>{evidence.decisions.map((d,index)=><section key={d.id} className="market-evidence-history" aria-label={`审阅记录 ${index+1}`}>
    <WorkspaceRecordFields rows={[["决定",d.choice==="exclude"?"排除":"保留/撤销排除"],["记录时间",formatWorkspaceTime(d.recorded_ms)],["原因",d.reason]]}/>
    <details className="market-evidence-reference"><WorkspaceDisclosureSummary>版本与确认记录</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["决定标识",d.id],["确认者",d.confirmed_by],["上一版本",d.previous??"无"]]}/></details>
   </section>)}</details>}
   <p className="market-evidence-note">{evidence.excluded?"该精确证据不参与当前估值；是否恢复估值仍由其余有效报价、市场状态和时效共同决定。":evidence.input.issues.length?"尚未排除或已追加保留；原始问题仍会阻断估值。":"该证据保留参与；其他质量和时效限制仍需核对。"}</p>
   {!readonly&&<WorkspaceFormSection title="人工审阅"><label>审阅原因<input aria-label={"审阅原因 "+evidence.input.request.id} value={reason} disabled={busy||!!preview} onChange={e=>setReason(e.target.value)}/></label><WorkspaceFormActions>
    <button type="button" disabled={busy||!reason.trim()||!!preview} onClick={()=>void prepare("exclude")} aria-label="预览排除此精确输入">预览排除</button><button type="button" disabled={busy||!reason.trim()||!!preview} onClick={()=>void prepare("keep")} aria-label="预览保留或撤销排除">预览保留</button>
   </WorkspaceFormActions></WorkspaceFormSection>}
   {preview&&<section className="market-evidence-preview" aria-label="市场证据决定预览"><WorkspaceFormSection title={preview.decision.choice==="exclude"?"准备追加排除决定":"准备追加保留决定"}>
    <WorkspaceRecordFields rows={[["原因",preview.decision.reason]]}/>
    <details className="market-evidence-reference"><WorkspaceDisclosureSummary>核对精确输入与校验值</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["输入标识",preview.decision.input_id],["冻结原始校验值",preview.decision.raw_sha256]]}/></details>
    <p className="market-evidence-note">原始文件和历史保留；此决定不生成成交、调账或官方值。</p>
    <label><input type="checkbox" checked={accepted} disabled={busy||uncertain} onChange={e=>setAccepted(e.target.checked)}/>我已核对精确ID、SHA和原因，明确追加此决定</label>
    <WorkspaceFormActions><button type="button" disabled={busy||!accepted||uncertain} onClick={()=>void confirm()} aria-label="明确确认市场证据决定">确认保存决定</button><button type="button" disabled={busy||uncertain} onClick={async()=>{try{const r=await request({action:"market_review_cancel"});if(r){setPreview(null);setAccepted(false)}}catch(error){setMessage(String(error))}}} aria-label="取消市场证据预览">取消预览</button>{uncertain&&<button type="button" disabled={busy} onClick={()=>void reconcile()} aria-label="核对本次市场证据决定">重新核对</button>}</WorkspaceFormActions>
   </WorkspaceFormSection></section>}
   {message&&<p className="market-evidence-note" role="status">{message}</p>}
  </div>
 </details>
}
