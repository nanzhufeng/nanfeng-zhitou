import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {useState} from "react";
import type {LedgerResponse} from "./Ledger";
type Request = {scope:{context:{owner:string;account:string;currency:string};listing:string};business_ms:number;known_ms:number};
type Entitlement = {application_id:string;currency:string;payable_ms:number;gross:string;tax:string;net:string;due:boolean;cash_booked:boolean};
type Cash = {root:string;amount:string;currency:string;effective_ms:number;source:string};
type View = {account:string;business_ms:number;as_of_ms:number;issues:string[];choices:{request:Request;entitlement:Entitlement;cash:Cash[];paid_receipt?:Saved}[]};
type Receipt = {request:Request;application_id:string;cash_root:string;cash_roots?:string[];entitlement_fingerprint:string;dividend_income_confirmed:boolean;recorded_ms:number;evidence:string};
type Preview = {token:string;receipt:Receipt;prefix:unknown};
type Saved = {token:string;receipt:Receipt};
type Result = LedgerResponse & {dividend_receipt_view?:View;dividend_receipt_preview?:Preview;dividend_receipt_saved?:Saved};
export type {View as DividendEntitlementView,Preview as DividendOriginalPreview,Receipt as DividendOriginalReceipt};
const stamp=(value:number)=>new Date(value).toISOString();
export function DividendReceiptPanel({readonly,request}:{readonly:boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>}) {
 const [cutoff,setCutoff]=useState(()=>new Date().toISOString().slice(0,23));
 const business=Date.parse(`${cutoff}Z`);
 const [accounts,setAccounts]=useState<{id:string;label:string;currency:string}[]>([]),[account,setAccount]=useState(""),[view,setView]=useState<View|null>(null),[application,setApplication]=useState(""),[root,setRoot]=useState(""),[evidence,setEvidence]=useState(""),[preview,setPreview]=useState<Preview|null>(null),[saved,setSaved]=useState<Saved|null>(null),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[message,setMessage]=useState("");
 const choice=view?.choices.find(c=>c.entitlement.application_id===application);
 const reset=()=>{setPreview(null);setSaved(null);setConfirmed(false)};
 async function run(action:"accounts"|"view"|"prepare"|"finish"|"read") {
  if(busy)return; setBusy(true);setMessage("");
  try {
   if(action==="accounts") {const r=await request({action:"accounts"});setAccounts(r.accounts);}
   else if(action==="view") {
    const r=await request({action:"dividend_receipt_view",account,business_ms:business}) as Result;
    if(!r.dividend_receipt_view||r.dividend_receipt_view.account!==account||r.dividend_receipt_view.business_ms!==business||r.dividend_receipt_view.choices.some(c=>c.request.scope.context.account!==account||c.request.business_ms!==business))throw Error("到账权益回包不属于所选账户或业务截止");
    setView(r.dividend_receipt_view);setApplication("");setRoot("");reset();
   } else if(action==="prepare") {
    reset();const r=await request({action:"dividend_receipt_prepare",draft:{account,business_ms:business,application_id:application,cash_root:root,evidence}}) as Result;
    const p=r.dividend_receipt_preview,c=choice?.cash.find(c=>c.root===root);
    if(!p||!c||!choice||p.receipt.request.business_ms!==business||p.receipt.request.scope.context.account!==account||p.receipt.request.scope.context.owner!==choice.request.scope.context.owner||p.receipt.request.scope.listing!==choice.request.scope.listing||p.receipt.application_id!==application||p.receipt.cash_root!==root||p.receipt.evidence!==evidence||!p.receipt.dividend_income_confirmed||!/^[a-f0-9]{64}$/.test(p.token))throw Error("到账预览与本次选择不一致，保留草稿供重新预览");
    setPreview(p);
   } else {
    if(!preview)throw Error("缺本次到账预览");
    const r=await request(action==="finish"?{action:"dividend_receipt_finish",token:preview.token,confirmed}:{action:"dividend_receipt_read",token:preview.token}) as Result;
    const s=r.dividend_receipt_saved;
    if(!s){setMessage("尚无本次已提交回执；保留预览，可核对后用原标识确认");return;}
    if(s.token!==preview.token||s.receipt.recorded_ms<preview.receipt.recorded_ms||JSON.stringify({...s.receipt,recorded_ms:preview.receipt.recorded_ms})!==JSON.stringify(preview.receipt))throw Error("到账回执不属于本次预览，保留原标识核对");
    setSaved(s);setMessage("到账关联已保存；原现金未重复入账，可更新收益汇总再冻结");
   }
  }catch(e){setMessage(String(e));}finally{setBusy(false);}
 }
 return <details className="ledger-settings"><summary>已应用现金分红 · 到账关联</summary>
  <p>读取已应用公司行为的本人权益，明确选择已入账的现金事实。来源档案尚不等于已应用权益，请先在已确认档案详情完成本人应用确认。关联只声明现金性质，不新增现金，也不等于券商外部认证。</p>
  <label>权益与现金核对截止（UTC）<WorkspaceDateTimeField aria-label="分红权益现金截止" disabled={busy} type="datetime-local" step="0.001" value={cutoff} onChange={e=>{setCutoff(e.target.value);setView(null);setApplication("");setRoot("");reset()}}/></label><p>请选择本人已确认完整历史覆盖内的截止时点；知识时间取本次读取。截止后的现金不列为候选，缺覆盖不推断完整权益。</p>{view&&<p>核对截止 {stamp(view.business_ms)} · 覆盖问题 {view.issues.join("；")||"无领域缺项；仍为本人声明"}</p>}
  <fieldset disabled={busy}><button onClick={()=>void run("accounts")}>读取本人账户</button><label>分红到账账户<select aria-label="分红到账账户" value={account} onChange={e=>{setAccount(e.target.value);setView(null);setApplication("");setRoot("");reset()}}><option value="">选择账户</option>{accounts.map(a=><option key={a.id} value={a.id}>{a.label} · {a.currency}</option>)}</select></label><button disabled={!account} onClick={()=>void run("view")}>读取已应用分红权益</button>
  {view&&<><p>读取时点 {stamp(view.as_of_ms)} · {view.choices.length} 项权益</p><label>分红权益<select aria-label="分红权益" value={application} onChange={e=>{setApplication(e.target.value);setRoot("");reset()}}><option value="">选择已应用权益</option>{view.choices.map(c=><option key={c.entitlement.application_id} value={c.entitlement.application_id}>{c.request.scope.listing} · 净额 {c.entitlement.net} {c.entitlement.currency} · {c.entitlement.cash_booked?"已关联":c.entitlement.due?"待到账核对":"未到付款日"}</option>)}</select></label>{view.choices.length===0&&<p>当前没有已应用的现金分红权益。不能从归档来源或同额现金推断权益。</p>}</>}
  {choice&&<><p>税前 {choice.entitlement.gross} · 税 {choice.entitlement.tax} · 净额 {choice.entitlement.net} {choice.entitlement.currency} · 付款 {stamp(choice.entitlement.payable_ms)}</p><label>已入账现金事实<select aria-label="分红现金事实" value={root} onChange={e=>{setRoot(e.target.value);reset()}}><option value="">本人核对并选择现金事实</option>{choice.cash.map(c=><option key={c.root} value={c.root}>{c.amount} {c.currency} · {stamp(c.effective_ms)} · {c.source} · {c.root}</option>)}</select></label>{!choice.cash.length&&<p>没有有效候选：需要同账户、同币种、精确净额且不早于付款日的现有正现金；已冲销或未来到账不能关联。</p>}<label>到账核对依据<textarea aria-label="分红到账核对依据" maxLength={2048} value={evidence} onChange={e=>{setEvidence(e.target.value);reset()}}/></label><button disabled={readonly||!root||!evidence.trim()} onClick={()=>void run("prepare")}>预览分红到账关联</button></>}
  {preview&&<section aria-label="分红到账关联预览"><p>账户 {preview.receipt.request.scope.context.account} · 应用 {preview.receipt.application_id} · 现金 {preview.receipt.cash_root}</p><p>{preview.receipt.evidence}</p><label><input type="checkbox" checked={confirmed} disabled={readonly||!!saved} onChange={e=>setConfirmed(e.target.checked)}/>我确认此现金为所选分红净额到账，不是存入、其他收入或重复现金</label><button disabled={readonly||!confirmed||!!saved} onClick={()=>void run("finish")}>确认关联现有现金</button><button onClick={()=>void run("read")}>核对本次到账回执</button></section>}
  </fieldset>{readonly&&<p>恢复工作区只读：可读取权益和回执，不能预览或确认关联。</p>}{message&&<p role="status">{message}</p>}
 </details>;
}
