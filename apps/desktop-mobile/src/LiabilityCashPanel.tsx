import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {CashPairingSummary,CashPairingComparison} from './CashPairingSummary';
import './cash-pairing-layout.css';
import {useEffect,useState} from "react";
import type {Account,LedgerResponse} from "./Ledger";
import {makeLiabilityCashPairDraft,makeLiabilityCashRevokeDraft} from "./liabilityRead";

type CashItem={liability_event:string;expected_cash:string;effective_ms:string;binding_event:string|null;cash_root:string|null;cash_event:string|null;actual_cash:string|null;status:"exact"|"missing"|"cash_revised_or_reversed"|"amount_mismatch"|"effective_time_mismatch"};
type CashReport={items:CashItem[];exact:number;unpaired:number;review_required:number;orphaned_bindings:string[]};
type BindingEvent={id:string;action:{kind:"pair";liability_event:string;cash_root:string}|{kind:"revoke";target:string;reason:string}};
export type LiabilityCashView={report:CashReport|null;blocked_reason:string|null;binding_events:BindingEvent[];cash_candidates:{root:string;event_id:string;amount:string;effective_ms:number;revision:number;evidence:{raw:number[]}}[]};
export type LiabilityCashPreview={token:string;event:BindingEvent;before:CashReport;after:CashReport};
export type LiabilityCashConfirmation={already_confirmed:boolean;view:LiabilityCashView};
type Response=LedgerResponse&{liability_cash_view?:LiabilityCashView|null;liability_cash_preview?:LiabilityCashPreview|null;liability_cash_confirmation?:LiabilityCashConfirmation|null};

const time=(value:string|number)=>new Date(Number(value)).toLocaleString("zh-CN",{hour12:false});
const statusText:Record<CashItem["status"],string>={exact:"精确",missing:"未配对",cash_revised_or_reversed:"现金已修订或冲正，需复核",amount_mismatch:"金额不一致",effective_time_mismatch:"业务时点不一致"};

export function LiabilityCashPanel({account,readonly,request,embedded=false}:{account:Account;readonly:boolean;embedded?:boolean;request:(value:Record<string,unknown>)=>Promise<LedgerResponse>}){
  const [view,setView]=useState<LiabilityCashView|null>(null),[preview,setPreview]=useState<LiabilityCashPreview|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState(""),[confirmed,setConfirmed]=useState(false);
  const [liability,setLiability]=useState(""),[cash,setCash]=useState(""),[evidence,setEvidence]=useState(""),[revoke,setRevoke]=useState(""),[reason,setReason]=useState("");
  useEffect(()=>{setView(null);setPreview(null);setConfirmed(false);setError("")},[account.id]);
  async function call(value:Record<string,unknown>):Promise<Response|null>{if(busy)return null;setBusy(true);setError("");try{return await request(value) as Response}catch(cause){setError(String(cause));return null}finally{setBusy(false)}}
  async function load(){const result=await call({action:"liability_cash_read",account:account.id});if(result?.liability_cash_view)setView(result.liability_cash_view)}
  async function preparePair(){try{const draft=makeLiabilityCashPairDraft(liability,cash,evidence);const result=await call({action:"liability_cash_pair_preview",account:account.id,...draft});if(result?.liability_cash_preview){setPreview(result.liability_cash_preview);setConfirmed(false)}}catch(cause){setError(String(cause))}}
  async function prepareRevoke(){try{const draft=makeLiabilityCashRevokeDraft(revoke,reason);const result=await call({action:"liability_cash_revoke_preview",account:account.id,...draft});if(result?.liability_cash_preview){setPreview(result.liability_cash_preview);setConfirmed(false)}}catch(cause){setError(String(cause))}}
  async function finish(){if(!preview)return;const result=await call({action:"liability_cash_confirm",token:preview.token});if(result?.liability_cash_confirmation){setView(result.liability_cash_confirmation.view);setPreview(null);setConfirmed(false);setLiability("");setCash("");setEvidence("");setRevoke("");setReason("")}}
  async function cancel(){if(preview)await call({action:"liability_cash_cancel",token:preview.token});setPreview(null);setConfirmed(false)}
  const revoked=new Set(view?.binding_events.flatMap(event=>event.action.kind==="revoke"?[event.action.target]:[])??[]);
  const active=view?.binding_events.filter(event=>event.action.kind==="pair"&&!revoked.has(event.id))??[];
  const pairedCashRoots=new Set(active.flatMap(event=>event.action.kind==="pair"?[event.action.cash_root]:[]));
 return <details className="cash-pairing-workspace workspace-form-layout" open={embedded||undefined} aria-label="负债现金配对"><summary hidden={embedded}>负债现金配对</summary>{embedded&&<h2>负债现金配对</h2>}
  <details className="cash-pairing-basis"><summary>配对规则</summary><p>把负债投影的现金影响与已经存在的现金事实人工关联。这里不创建、修改或冲正现金。</p></details>
  <WorkspaceFormActions><button className="secondary" disabled={busy||!!preview} onClick={()=>void load()}>读取负债现金配对</button></WorkspaceFormActions>
  {view&&<>{view.blocked_reason&&<p role="status">{view.blocked_reason}</p>}{view.report&&<><CashPairingSummary report={view.report}/><div className="cash-pairing-records">{view.report.items.map(item=><article className="cash-pairing-record" key={item.liability_event}>
   <h4>{account.currency} · {statusText[item.status]}</h4><WorkspaceRecordFields rows={[["应有现金",`${item.expected_cash} ${account.currency}`],["当前现金",item.actual_cash===null?"未知":`${item.actual_cash} ${account.currency}`],["业务时点",time(item.effective_ms)]]}/>
   <details><summary>负债与现金来源</summary><WorkspaceRecordFields rows={[["负债事实",item.liability_event],["配对记录",item.binding_event??"未配对"],["现金来源",item.cash_root??"未提供"],["现金事实",item.cash_event??"未提供"]]}/></details>
  </article>)}</div>{view.report.orphaned_bindings.length>0&&<details><summary>待复核关联 · {view.report.orphaned_bindings.length} 条</summary><p>{view.report.orphaned_bindings.join("、")}</p></details>}</>}
  {!readonly&&view.report&&<fieldset disabled={busy||!!preview}>
   <WorkspaceFormSection title="配对现有现金事实"><label>未配对负债现金影响<select aria-label="未配对负债现金影响" value={liability} onChange={event=>setLiability(event.target.value)}><option value="">请选择</option>{view.report.items.filter(item=>item.status==="missing").map(item=><option key={item.liability_event} value={item.liability_event}>{item.expected_cash} {account.currency} · {time(item.effective_ms)}</option>)}</select></label><label>当前有效现金事实<select aria-label="当前有效现金事实" value={cash} onChange={event=>setCash(event.target.value)}><option value="">请选择</option>{view.cash_candidates.filter(item=>!pairedCashRoots.has(item.root)).map(item=><option key={item.root} value={item.root}>{item.amount} {account.currency} · {time(item.effective_ms)} · 修订 {item.revision}</option>)}</select></label><label className="wide">单行配对依据<input value={evidence} onChange={event=>setEvidence(event.target.value)}/></label></WorkspaceFormSection>
   <p className="hint">金额或业务时点不一致会留在“需复核”，不会被伪装成精确配对。</p><WorkspaceFormActions><button disabled={!liability||!cash||!evidence.trim()} onClick={()=>void preparePair()}>生成现金配对预览</button></WorkspaceFormActions>
   {active.length>0&&<><WorkspaceFormSection title="撤回现有配对"><label>现有配对<select aria-label="现有配对" value={revoke} onChange={event=>setRevoke(event.target.value)}><option value="">请选择待撤回配对</option>{active.map(event=>event.action.kind==="pair"&&<option key={event.id} value={event.id}>{event.action.liability_event} ↔ {event.action.cash_root}</option>)}</select></label><label>单行撤回理由<input value={reason} onChange={event=>setReason(event.target.value)}/></label></WorkspaceFormSection><WorkspaceFormActions><button className="secondary" disabled={!revoke||!reason.trim()} onClick={()=>void prepareRevoke()}>生成配对撤回预览</button></WorkspaceFormActions></>}
  </fieldset>}</>}
  {preview&&<section className="cash-pairing-preview" aria-label="负债现金配对确认预览"><h3>负债现金配对待确认 · 尚未写入</h3><CashPairingComparison before={preview.before} after={preview.after}/><label className="review-check"><input type="checkbox" checked={confirmed} onChange={event=>setConfirmed(event.target.checked)}/>我已核对负债、现有现金事实、金额、时点和依据，确认只追加配对或撤回记录，不改现金。</label><WorkspaceFormActions><button disabled={busy||!confirmed} onClick={()=>void finish()}>确认写入现金配对</button><button className="secondary" disabled={busy} onClick={()=>void cancel()}>取消现金配对预览</button></WorkspaceFormActions></section>}
  <div className="cash-pairing-feedback" aria-live="polite">{busy&&<p>正在核验负债现金配对…</p>}{error&&<p role="alert">{error.replace(/^Error:\s*/,"")}</p>}</div>
 </details>;
}
