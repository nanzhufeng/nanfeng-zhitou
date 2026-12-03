import {fundInstitutionOptions,fundInstitutionRecord,newFundInstitutionPlatform,type FundInstitution} from './fundInstitutions';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {FundPlatformStatus} from './FundPlatformStatus';
import {pendingTime} from './pendingSourceProtocol';
import './fund-platform-layout.css';
import {useCallback,useEffect,useState} from "react";
import {sameFundDraft,uniqueFundReceipt} from "./fundDraftReceipt";
import {checkedFundHistory} from './fundHistoryIntegrity';
import {useJournalDraft} from "./JournalDraftState";
import {useFundReplacement} from "./FundDraftReplacement";
import {ManualFundTranscription} from "./ManualFundTranscription";
import {FundOriginalEvidence} from "./FundOriginalEvidence";
import {FundOriginalArchive} from "./FundOriginalArchive";
import type {LedgerResponse} from "./Ledger";
import {fundOriginalResult} from './fundOriginalResult';
import {FundAccountCash} from './FundAccountCash';
import {FundPendingSource} from './FundPendingSource';
import {FundPendingRedemption} from './FundPendingRedemption';
import {FundActualSettlement} from './FundActualSettlement';
type Profile={id:string;account_reference:string;capabilities?:string[];enabled:boolean;recorded_ms:number;source_summary:string};
type Wire={fund_code:string;currency:string;scope:string;shares:string;nav:string;book_cost?:string;cost_basis?:string;as_of_ms:number;nav_date_ms:number;disclosure_date_ms:number;status:string;source:string;source_method?:string;original_reference?:{original_id:string;original_sha256:string;account_reference:string;locator:string;reviewed:boolean}};
export type FundFile={id:string;profile_id:string;name:string;raw:number[];raw_sha256:string;received_ms:number;parsed:Wire|null;issues:string[]};
type Valuation={confirmed_value:string|null;estimated_value:string|null;reason:string|null;pending_orders:number;input_fingerprint:string};
type Report={projection?:{version?:string;projection?:{version:string}};result:"matched"|{difference:{shares:boolean;nav:boolean;nav_date:boolean}}|{unknown:{reason:string}};input_fingerprint:string};
export type FundReceipt={file_id:string;confirmed_ms:number;report:Report};
type CostComparison={state:"compared";source_cost:string;local_cost:string;difference:string;shares_match:boolean}|{state:"unknown";reason:string};
export type FundView={institutions?:FundInstitution[];accounts:{account:{id:string;owner?:string;platform:string;label:string;created_ms:number};profile:Profile}[];platforms:{platform:string;configured:boolean;enabled:boolean;connected:boolean;verified:boolean;profile:Profile|null}[];files:{account_reference:string;account_label:string;account_legacy_unverified:boolean;file:FundFile;receipt:FundReceipt|null;current:Report|null;valuation:Valuation|null;cost_comparison?:CostComparison|null}[];next_cursor?:string|null};
type FundLookup={complete:boolean;item:FundView['files'][number]|null};
export type FundPreview={token:string;file:FundFile};
const names:Record<string,string>={southern:"南方",ccb:"建信",huaan:"华安",invesco_great_wall:"景顺长城",gf:"广发"};
export const fundPlatformNames = names;
const reconciliationReasons:Record<string,string>={invalid_snapshot:"来源声明无效",estimated_snapshot:"来源声明为估算值",projection_not_ready:"基金投影尚未就绪",identity_currency_or_cutoff_mismatch:"身份、币种或截止时点不一致",conflicting_statements:"同一截止存在冲突的来源声明"};
export function outcome(r:Report){if(r.result==="matched")return "份额、净值及净值日期已匹配；成本、现金与在途须独立核对";if("unknown" in r.result)return "暂不能判定："+(reconciliationReasons[r.result.unknown.reason]??"对账原因未识别，须复核")+"；不按零处理，也不据此改写持仓";const fields=Object.entries(r.result.difference).filter(([,v])=>v).map(([key])=>({shares:"份额",nav:"净值",nav_date:"净值日期"}[key]??"字段待核实")).join("、");return "存在差异："+fields+"；请核对独立确认资料与来源声明，不据此改写持仓"}
function SourceCost({file,cost}:{file:FundFile;cost?:CostComparison|null}){
 const reasons={...reconciliationReasons,source_cost_missing:"来源未提供剩余账面成本，不能当零",cost_numeric_overflow:"成本差额超出精确十进制范围"};
 return <section aria-label="来源账面成本核对"><p>来源剩余账面成本：{file.parsed?.book_cost??"未提供"} {file.parsed?.currency}</p>
 {cost?.state==="compared"?<><p role={cost.difference!=="0"?"alert":"status"}>成本{cost.difference==="0"?"已匹配":"存在差异"}：来源 {cost.source_cost} · 本地投影 {cost.local_cost} · 差额（来源减本地）{cost.difference} {file.parsed?.currency}</p>{!cost.shares_match&&<p role="alert">份额也不一致，先核对遗漏交易或份额口径，不能仅改成本消除差额。</p>}</>:<p>成本暂不能判定：{cost?.state==="unknown"?(reasons[cost.reason as keyof typeof reasons]??"原因未识别，须复核"):"须确认来源并读取当前投影"}</p>}
 <p>只比较该截止的剩余账面成本，不含累计投入、市值、现金或在途。核对期初成本、遗漏交易、费用及分红再投；补录或更正须在既有入口独立审阅，不自动消除差额。</p></section>;
}
function Evidence({file,request,cost}:{file:FundFile;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;cost?:CostComparison|null}){const w=file.parsed;return <section className="fund-statement-evidence" aria-label="基金声明来源字段">
 <WorkspaceRecordFields rows={[["资料名称",file.name],["资料方式",w?.source_method==="manual_transcription"?(w.original_reference?"本人抄录，已关联加密原件，外部未验证":"本人抄录，原对账单未归档"):"本地文件导入"],...(w?[["基金代码",w.fund_code],["币种",w.currency],["声明范围",w.scope==="single_fund_position"?"单只基金持仓":"范围待核实"],["来源状态",w.status==="estimated"?"估算，不能判为已匹配":w.status==="confirmed"?"来源声明已确认，外部未验证":"状态待核实"],["来源份额",w.shares],["来源净值",w.nav],["份额截止",pendingTime(String(w.as_of_ms))],["净值日期",pendingTime(String(w.nav_date_ms))],["披露日期",pendingTime(String(w.disclosure_date_ms))],["原件来源说明",w.source]] as [string,string][]:[])]}/>
 <details className="fund-source-identifiers"><summary>声明标识与原始时间</summary><WorkspaceRecordFields rows={[["声明",file.id],["配置版本",file.profile_id],["SHA-256",file.raw_sha256],...(w?[["原范围",w.scope],["原状态",w.status],["份额截止（UTC毫秒）",String(w.as_of_ms)],["净值日期（UTC毫秒）",String(w.nav_date_ms)],["披露日期（UTC毫秒）",String(w.disclosure_date_ms)]] as [string,string][]:[])]}/></details>
 {w&&<SourceCost file={file} cost={cost}/>} {file.issues.length>0&&<p role="status">解析问题：{file.issues.join(" / ")}</p>}
 <details><summary>{w?.source_method==="manual_transcription"?"归档的抄录文本":"原始JSON证据"}</summary><pre style={{whiteSpace:"pre-wrap",overflowWrap:"anywhere"}}>{new TextDecoder().decode(new Uint8Array(file.raw))}</pre></details><FundOriginalEvidence file={file} request={request}/>
 </section>}
function fundError(value:unknown):string{return value instanceof Error?value.message:typeof value==='string'?value:'基金资料操作未完成，请读取本地记录核对。'}
export function FundPanel({readonly,request:incomingRequest,onReviewCash,onReviewOrders}:{readonly:boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;onReviewCash?:(account:string)=>void;onReviewOrders?:(account:string)=>void}){
 const request=useCallback(async(o:Record<string,unknown>)=>{const response=await incomingRequest(o);if(o.action==='fund_view'||o.action==='fund_history_page'||response.fund_view)checkedFundHistory(response.fund_view!);const lookup=(response as LedgerResponse&{fund_lookup?:FundLookup}).fund_lookup;if(lookup?.item)checkedFundHistory({accounts:[],platforms:[],files:[lookup.item]});if(o.action==='fund_original_candidate'||o.action==='fund_original'){const original=fundOriginalResult(response);return {...response,fund_account_original:null,fund_original:original}}return response},[incomingRequest]);
 const [accountId,setAccountId]=useState("new"),[accountLabel,setAccountLabel]=useState("");
 const [toolsOpen,setToolsOpen]=useState<boolean|null>(null);
 const [institutionName,setInstitutionName]=useState(""),[institutionKind,setInstitutionKind]=useState<"sales_channel"|"direct_sales">("sales_channel");
 const [manualDirty,setManualDirty]=useState(false),[manualRevision,setManualRevision]=useState(0);
 const [originalDirty,setOriginalDirty]=useState(false),[originalLocked,setOriginalLocked]=useState(false);
 const [cashDirty,setCashDirty]=useState(false),[cashLocked,setCashLocked]=useState(false);
 const [sourceDirty,setSourceDirty]=useState(false),[sourceLocked,setSourceLocked]=useState(false);
 const [redemptionDirty,setRedemptionDirty]=useState(false),[redemptionLocked,setRedemptionLocked]=useState(false);
 const [actualDirty,setActualDirty]=useState(false),[actualLocked,setActualLocked]=useState(false);
 const [configEdited,setConfigEdited]=useState(false);
 const [pending,setPending]=useState<{operation:Record<string,unknown>;beforeProfiles:string[];preview:FundPreview|null}|null>(null);
 const [view,setView]=useState<FundView|null>(null),[platform,setPlatform]=useState("southern"),[reason,setReason]=useState(""),[enabled,setEnabled]=useState(false),[configConfirm,setConfigConfirm]=useState(false),[file,setFile]=useState<File|null>(null),[permission,setPermission]=useState(false),[preview,setPreview]=useState<FundPreview|null>(null),[confirmed,setConfirmed]=useState(false),[working,setBusy]=useState(false),[message,setMessage]=useState("");
 const names={...fundPlatformNames,...fundInstitutionOptions(view)};
 const duplicateInstitution=Boolean(view?.institutions?.some(row=>row.label===institutionName.trim()&&row.kind===institutionKind&&Object.prototype.hasOwnProperty.call(names,`institution_${row.id}`)));
 const busy=working||originalLocked||cashLocked||sourceLocked||redemptionLocked||actualLocked;
 const [pageCursors,setPageCursors]=useState<(string|null)[]>([null]);
 function resetView(v:FundView){setView(v);setPageCursors([null])}
 async function loadPage(before:string|null,back=false){
  setBusy(true);setMessage("");try{
   const r=await request({action:"fund_history_page",before});const v=r.fund_view;
   if(!v||v.files.length>30||v.next_cursor&&(v.next_cursor===before||!back&&pageCursors.includes(v.next_cursor))||!back&&v.files.some(row=>view?.files.some(current=>current.file.id===row.file.id)))throw new Error("基金历史分页未返回有进度的有界结果");
   setView(v);setPageCursors(previous=>back?previous.slice(0,-1):[...previous,before]);
  }catch(e){setMessage("历史页读取失败，保留当前页："+fundError(e))}finally{setBusy(false)}
 }
 async function checkedHistory(history:FundView,p:{operation:Record<string,unknown>;beforeProfiles:string[];preview:FundPreview|null}){
  const o=p.operation;
  if(o.action!=="fund_archive"&&o.action!=="fund_confirm")return {history,complete:true};
  const query=o.action==="fund_archive"?{action:"fund_file_match",profile_id:o.profile_id,raw:o.raw}:{action:"fund_file_by_id",file_id:p.preview?.file.id};
  if(o.action==="fund_confirm"&&!p.preview)throw new Error("缺本次精确基金声明预览");
  const r=await request(query) as LedgerResponse&{fund_lookup?:FundLookup};
  if(!r.fund_lookup||r.fund_lookup.complete!==true)throw new Error("精确基金资料核对未完整返回");
  return {history:{...history,files:r.fund_lookup.item?[r.fund_lookup.item]:[]},complete:true};
 }
 function inspect(history:FundView,p:{operation:Record<string,unknown>;beforeProfiles:string[];preview:FundPreview|null}){
  const o=p.operation;
  if(o.action==="fund_confirm"){
   const row=uniqueFundReceipt(history.files,row=>row.file.id===p.preview?.file.id);
   return row&&row.receipt&&sameFundDraft(row.file,p.preview?.file)?{fund_receipt:row.receipt}:null;
  }
  if(o.action==="fund_archive"){
   const row=uniqueFundReceipt(history.files,row=>row.file.profile_id===o.profile_id&&sameFundDraft(row.file.raw,o.raw));
   return row?{fund_file:row.file}:null;
  }
  const rows=o.action==="fund_configure"?history.platforms.filter(row=>row.platform===o.platform&&row.profile).map(row=>({profile:row.profile!,id:"",label:""})):history.accounts.filter(row=>row.account.platform===o.platform&&(!o.account_id||row.account.id===o.account_id)&&row.account.label===o.label).map(row=>({profile:row.profile,id:row.account.id,label:row.account.label}));
  const row=uniqueFundReceipt(rows,row=>{if(p.beforeProfiles.includes(row.profile.id)||row.profile.enabled!==o.enabled||row.profile.source_summary!==o.reason)return false;if(o.action!=="fund_institution_account_configure")return true;const account=history.accounts.find(a=>a.account.id===row.id),institution=fundInstitutionRecord(String(o.platform),account?.account.owner,history.institutions);const expected=o.institution as {label?:string;kind?:string}|undefined;return Boolean(institution&&expected&&institution.label===expected.label&&institution.kind===expected.kind)});
  return row?{fund_profile:row.profile}:null;
 }
 function clearSaved(o:Record<string,unknown>,r:{fund_file?:FundFile;fund_receipt?:FundReceipt;fund_profile?:Profile}){
  if(r.fund_profile){setConfigEdited(false);setReason("");setConfigConfirm(false);if(o.action==="fund_institution_account_configure"){setPlatform(String(o.platform));setInstitutionName("");}}
  if(r.fund_receipt){setPreview(null);setConfirmed(false)}
  if(r.fund_file){if(o.name===file?.name){setFile(null);setPermission(false)}setPreview(null);if(r.fund_file.name!==o.name)setMessage("相同配置与原文已归档，复用原名称记录："+r.fund_file.name+"；未新增或改名。")}
 }
  async function run(o:Record<string,unknown>){
   if((originalLocked||cashLocked||sourceLocked||redemptionLocked)&&o.action!=="fund_view"){setMessage("基金原件或来源正在保存或结果未确定，请先核对保存状态。");return}
  if(pending&&o.action!=="fund_view"){setMessage("上次写入结果未确定，请先核对基金资料历史。");return}
  setBusy(true);setMessage("");
  const tracked=["fund_configure","fund_account_configure","fund_institution_account_configure","fund_archive","fund_confirm"].includes(String(o.action));
  const attempt={operation:o,beforeProfiles:[...(view?.accounts.map(a=>a.profile.id)??[]),...(view?.platforms.flatMap(p=>p.profile?[p.profile.id]:[])??[])],preview};
  try{
   const r=await request(o);if(r.fund_view)resetView(r.fund_view);
   if(r.fund_preview){setPreview(r.fund_preview);setConfirmed(false)}
   if(tracked){const read=await request({action:"fund_view"});if(!read.fund_view)throw new Error("正常基金资料视图未返回");resetView(read.fund_view);const checked=await checkedHistory(read.fund_view,attempt);const saved=inspect(checked.history,attempt);if(!saved)throw new Error("正常重读未找到唯一且内容一致的本次写入");clearSaved(o,saved);setPending(null);return {...r,...saved,fund_view:read.fund_view}}
   return r;
  }catch(e){if(tracked)setPending(attempt);setMessage(fundError(e)+ (tracked?"；写入结果未确定，核对前禁止再次提交。":""))}finally{setBusy(false)}
 }
 async function recover(){if(!pending)return;setBusy(true);setMessage("");try{const r=await request({action:"fund_view"});if(!r.fund_view)throw new Error("正常基金资料视图未返回");resetView(r.fund_view);const checked=await checkedHistory(r.fund_view,pending);const saved=inspect(checked.history,pending);
  if(saved){clearSaved(pending.operation,saved);if(saved.fund_profile){const account=r.fund_view.accounts.find(a=>a.profile.id===saved.fund_profile?.id);if(account){setAccountId(account.account.id);setAccountLabel(account.account.label);setEnabled(account.profile.enabled)}}if(saved.fund_file&&pending.operation.name!==file?.name){setManualRevision(v=>v+1);setManualDirty(false)}setPending(null);setMessage(saved.fund_file&&saved.fund_file.name!==pending.operation.name?"正常重读已核实相同配置与原文，复用原名称记录："+saved.fund_file.name+"；未新增或改名，未重复提交。":"正常重读已核实本次写入，未重复提交。")}
  else {
   const o=pending.operation;
   const exists=o.action==="fund_confirm"?checked.history.files.some(row=>row.file.id===pending.preview?.file.id&&Boolean(row.receipt)):
    o.action==="fund_archive"?checked.history.files.length>0:
    o.action==="fund_configure"?r.fund_view.platforms.some(row=>row.platform===o.platform&&row.profile&&!pending.beforeProfiles.includes(row.profile.id)):
    r.fund_view.accounts.some(row=>row.account.platform===o.platform&&(!o.account_id||row.account.id===o.account_id)&&!pending.beforeProfiles.includes(row.profile.id));
   if(exists||checked.history.files.length>0&&(o.action==="fund_archive"||o.action==="fund_confirm"))setMessage("同一来源或账户存在新记录但内容不一致，输入保留并继续锁定；请核对来源历史。");
   else {setPending(null);if(o.action==="fund_confirm"){setPreview(null);setConfirmed(false)}setMessage("正常重读确认没有本次写入，输入保留；请重新预览或审阅后提交。")}
  }
 }catch(e){setMessage("核对失败，继续锁定："+fundError(e))}finally{setBusy(false)}}
 useEffect(()=>{void run({action:"fund_view"})},[]);
  const dirty=Boolean(pending||configEdited||reason||configConfirm||file||permission||preview||confirmed||manualDirty||originalDirty||cashDirty||sourceDirty||redemptionDirty||actualDirty);
  useJournalDraft(dirty,Boolean(pending)||originalLocked||cashLocked||sourceLocked||redemptionLocked||actualLocked);
  const replacement=useFundReplacement(dirty,Boolean(pending)||originalLocked||cashLocked||sourceLocked||redemptionLocked||actualLocked);
 function discard(){setInstitutionName("");setInstitutionKind("sales_channel");setConfigEdited(false);setReason("");setFile(null);setPermission(false);setManualRevision(v=>v+1);setManualDirty(false);setCashDirty(false);setSourceDirty(false);setRedemptionDirty(false);setActualDirty(false)}
 const legacy=view?.platforms.find(p=>p.platform===platform);
 const selectedAccount=view?.accounts.find(a=>a.account.id===accountId&&a.account.platform===platform);
 const selected=accountId==="legacy"?legacy:selectedAccount?{profile:selectedAccount.profile,enabled:selectedAccount.profile.enabled}:undefined;
 const manualProfile=selected?.profile??null;
 const accountName=(profileId:string)=>{const a=view?.files.find(a=>a.file.profile_id===profileId);return a?a.account_label:"账户待核对"};
 const historyControls=view&&<section aria-label="基金资料历史分页"><p>本页 {view.files.length} 条 · {view.next_cursor?"还有更早资料":"已到历史末页"}；每页最多30条。写入核对独立读取精确记录。</p>{pageCursors.length>1&&<button disabled={busy} onClick={()=>void loadPage(pageCursors[pageCursors.length-2],true)}>返回较新基金资料</button>}{view.next_cursor&&<button disabled={busy} onClick={()=>void loadPage(view.next_cursor!)}>读取更早基金资料</button>}</section>;
 return <details open className="fund-platform-workspace workspace-form-layout" aria-label="基金平台资料与只读对账"><summary>基金平台资料与只读对账</summary>{replacement.notice}{pending&&<p role="alert">基金写入结果未确定。<button type="button" disabled={busy} onClick={()=>void recover()}>核对本次基金资料写入</button></p>}<details className="fund-reconciliation-basis"><summary>资料与对账口径</summary><p>仅本地资料审阅。购买渠道不代表基金管理人；配置不表示平台已连接或验证；无已确认基金订单时对账状态保持未知，估算净值不能判为已匹配。</p></details><WorkspaceFormActions><button disabled={busy||Boolean(pending)} onClick={()=>void run({action:"fund_view"})}>读取基金平台与资料历史</button></WorkspaceFormActions>{view&&<><details className="fund-platform-overview"><summary>平台与账户状态</summary><FundPlatformStatus view={view} names={names}/></details>{!readonly&&<details className="fund-platform-tools" aria-label="基金账户与来源录入" open={toolsOpen??view.files.length===0} onToggle={e=>{if(e.target===e.currentTarget)setToolsOpen(e.currentTarget.open)}}><summary>账户配置与来源录入</summary>{!readonly&&<><WorkspaceFormSection title="本地账户配置"><label>购买渠道<select aria-label="基金平台" value={platform} disabled={busy||Boolean(pending)} onChange={e=>{const value=e.target.value;replacement.replace(()=>{discard();setPlatform(value);setAccountId("new");setAccountLabel("");setEnabled(false);setPreview(null);setConfigConfirm(false);setConfirmed(false);void run({action:"fund_cancel"})})}}>{Object.entries(names).map(([k,v])=><option key={k} value={k}>{v}</option>)}<option value="new_institution">新增购买渠道</option></select></label>{platform==="new_institution"&&<><label>购买渠道名称<input aria-label="购买渠道名称" value={institutionName} maxLength={40} disabled={busy||Boolean(pending)} onChange={e=>{setInstitutionName(e.target.value);setConfigEdited(true);setConfigConfirm(false)}}/></label><label>渠道类型<select aria-label="购买渠道类型" value={institutionKind} disabled={busy||Boolean(pending)} onChange={e=>{setInstitutionKind(e.target.value as "sales_channel"|"direct_sales");setConfigEdited(true);setConfigConfirm(false)}}><option value="sales_channel">销售渠道</option><option value="direct_sales">基金公司直销</option></select></label>{duplicateInstitution&&<p role="status">已有同名购买渠道，请选择已有渠道，再新增独立账户。</p>}</>}<label>本地基金账户<select aria-label="本地基金账户" value={accountId} disabled={busy||Boolean(pending)} onChange={e=>{const value=e.target.value;replacement.replace(()=>{discard();setAccountId(value);setAccountLabel(view.accounts.find(a=>a.account.id===value)?.account.label??"");setEnabled(value==="legacy"?!!legacy?.enabled:!!view.accounts.find(a=>a.account.id===value)?.profile.enabled);setPreview(null);setConfirmed(false);setConfigConfirm(false);void run({action:"fund_cancel"})})}}><option value="new">新增独立账户</option>{Object.prototype.hasOwnProperty.call(fundPlatformNames,platform)&&<option value="legacy">历史逻辑槽（账户归属待核实）</option>}{view.accounts.filter(a=>a.account.platform===platform).map((a,index)=><option key={a.account.id} value={a.account.id}>{index+1}. {a.account.label}</option>)}</select></label>{accountId!=="legacy"&&<label>账户本地别名<input aria-label="基金账户本地别名" value={accountLabel} disabled={busy||Boolean(pending)||accountId!=="new"} onChange={e=>{setConfigEdited(true);setAccountLabel(e.target.value);setConfigConfirm(false)}}/></label>}<label>配置理由<input aria-label="基金配置理由" value={reason} disabled={busy||Boolean(pending)} onChange={e=>setReason(e.target.value)}/></label><p>{accountId==="legacy"?"历史平台逻辑槽，真实账户归属待核实；保留原资料，不自动分配给新账户。":"请为每个真实账户单独创建本地身份；同名不会合并。仅填别名，不填账号或凭据。"}</p><label><input style={{width:"auto",minHeight:0}} type="checkbox" checked={enabled} disabled={busy||Boolean(pending)} onChange={e=>{setConfigEdited(true);setEnabled(e.target.checked)}}/>{accountId==="legacy"?"启用本地文件导入权限":"启用本地文件导入及本人手工抄录权限"}</label><label><input style={{width:"auto",minHeight:0}} type="checkbox" checked={configConfirm} disabled={busy||Boolean(pending)} onChange={e=>setConfigConfirm(e.target.checked)}/>明确追加本地配置版本</label></WorkspaceFormSection><WorkspaceFormActions><button disabled={busy||Boolean(pending)||!configConfirm||!reason.trim()||(accountId!=="legacy"&&!accountLabel.trim())||(platform==="new_institution"&&(!institutionName.trim()||duplicateInstitution))} onClick={async()=>{setPreview(null);let operation:Record<string,unknown>;try{operation=platform==="new_institution"?{action:"fund_institution_account_configure",platform:newFundInstitutionPlatform(),institution:{label:institutionName,kind:institutionKind},label:accountLabel,enabled,reason,confirmed:configConfirm}:accountId==="legacy"?{action:"fund_configure",platform,enabled,reason,confirmed:configConfirm}:{action:"fund_account_configure",platform,account_id:accountId==="new"?null:accountId,label:accountLabel,enabled,reason,confirmed:configConfirm}}catch(e){setMessage(e instanceof Error?e.message:'购买渠道标识未能建立。');return}const r=await run(operation);const configured=r as (LedgerResponse&{fund_profile?:Profile})|undefined;const exact=configured?.fund_view?.accounts.find(a=>a.profile.id===configured.fund_profile?.id);if(exact){setAccountId(exact.account.id);setEnabled(exact.profile.enabled)}if(configured?.fund_profile){setConfigEdited(false);setReason("");setConfigConfirm(false)}}}>确认保存基金平台配置</button></WorkspaceFormActions>
 {manualProfile?.capabilities?.includes("manual_confirmation")&&selected?.enabled&&<FundOriginalArchive key={manualProfile.id+":"+manualRevision} profileId={manualProfile.id} accountReference={manualProfile.account_reference} disabled={working||cashLocked||sourceLocked||redemptionLocked||actualLocked||Boolean(pending)} request={request} onDirtyChange={setOriginalDirty} onLockedChange={setOriginalLocked}/>}
 <ManualFundTranscription key={manualRevision} onDirtyChange={setManualDirty} profileId={manualProfile?.id??null} accountReference={manualProfile?.account_reference} onOriginals={async(offset)=>{if(!manualProfile)throw Error("请先选择当前基金账户");const r=await request({action:"fund_originals",profile_id:manualProfile.id,offset});if(!r.fund_originals)throw Error("原件清单未返回");return r.fund_originals}} onReadOriginal={async(originalId)=>{if(!manualProfile)throw Error("请先选择当前基金账户");const r=await request({action:"fund_original_candidate",profile_id:manualProfile.id,original_id:originalId});if(!r.fund_original)throw Error("原件未返回");return r.fund_original}} enabled={!!selected?.enabled&&manualProfile?.capabilities?.includes("manual_confirmation")===true} busy={busy||Boolean(pending)||originalLocked} onArchive={async(name,raw)=>{if(!manualProfile)return false;const saved=await run({action:"fund_archive",profile_id:manualProfile.id,name,raw,authorized:true});if(saved?.fund_file&&!saved.fund_file.issues.length)await run({action:"fund_prepare",file_id:saved.fund_file.id});return Boolean(saved?.fund_file)}}/> <details><summary>归档本地合成基金JSON</summary><details><summary>文件格式与字段说明</summary><p>文件至多16KiB；版本1、scope=single_fund_position，明确fund_code、currency、shares/nav字符串、as_of_ms、nav_date_ms、disclosure_date_ms、status（confirmed/estimated）、source。时间均为UTC毫秒。原文中不填账号、密码或令牌。</p></details><WorkspaceFormSection title="基金资料文件"><label>选择本地文件<input aria-label="本地基金JSON" type="file" accept=".json" disabled={busy||Boolean(pending)||originalLocked} onChange={e=>setFile(e.target.files?.[0]??null)}/></label><label><input style={{width:"auto",minHeight:0}} type="checkbox" checked={permission} disabled={busy||Boolean(pending)||originalLocked} onChange={e=>setPermission(e.target.checked)}/>确认本地存储与展示权限</label></WorkspaceFormSection><WorkspaceFormActions><button disabled={busy||Boolean(pending)||originalLocked||!file||!permission||!selected?.enabled} onClick={async()=>{if(!file||!selected?.profile)return;if(file.size>16384){setMessage("基金资料上限16KiB");return}await run({action:"fund_archive",profile_id:selected.profile.id,name:file.name,raw:Array.from(new Uint8Array(await file.arrayBuffer())),authorized:permission})}}>归档基金原始资料</button></WorkspaceFormActions></details></>}
 {!readonly&&manualProfile&&<FundAccountCash key={'cash:'+manualProfile.id+':'+manualRevision} profile={manualProfile} readonly={readonly} disabled={working||originalLocked||sourceLocked||redemptionLocked||actualLocked||Boolean(pending)} request={request} onDirtyChange={setCashDirty} onLockedChange={setCashLocked} onReviewCash={onReviewCash}/>}
 {!readonly&&selectedAccount&&<FundPendingSource key={'pending-source:'+manualProfile!.id+':'+manualRevision} profile={manualProfile!} readonly={false} disabled={working||originalLocked||cashLocked||redemptionLocked||actualLocked||Boolean(pending)} request={request} onDirtyChange={setSourceDirty} onLockedChange={setSourceLocked} onReviewOrders={onReviewOrders}/>}
 {!readonly&&selectedAccount&&<FundPendingRedemption key={'redemption-source:'+manualProfile!.id+':'+manualRevision} profile={manualProfile!} files={view.files} readonly={false} disabled={working||originalLocked||cashLocked||sourceLocked||actualLocked||Boolean(pending)} request={request} onDirtyChange={setRedemptionDirty} onLockedChange={setRedemptionLocked} onReviewOrders={onReviewOrders}/>}
 {!readonly&&selectedAccount&&<FundActualSettlement key={'actual-source:'+manualProfile!.id+':'+manualRevision} profile={manualProfile!} readonly={false} disabled={working||originalLocked||cashLocked||sourceLocked||redemptionLocked||Boolean(pending)} request={request} onDirtyChange={setActualDirty} onLockedChange={setActualLocked}/>}
 </details>}
 {readonly&&view.accounts.map(a=><FundActualSettlement key={'readonly-actual:'+a.profile.id} profile={a.profile} readonly disabled={working||originalLocked||Boolean(pending)} request={request} onDirtyChange={()=>{}} onLockedChange={()=>{}}/>)}
 {readonly&&view.accounts.map(a=><FundPendingRedemption key={'readonly-redemption:'+a.profile.id} profile={a.profile} files={[]} readonly disabled={working||originalLocked||Boolean(pending)} request={request} onDirtyChange={()=>{}} onLockedChange={()=>{}}/>)}
 {readonly&&view.accounts.map(a=><FundPendingSource key={'readonly-pending:'+a.profile.id} profile={a.profile} readonly disabled={working||originalLocked||Boolean(pending)} request={request} onDirtyChange={()=>{}} onLockedChange={()=>{}}/>)}
 {readonly&&view.accounts.map(a=><FundAccountCash key={'readonly-cash:'+a.profile.id} profile={a.profile} readonly disabled={working||originalLocked||Boolean(pending)} request={request} onDirtyChange={()=>{}} onLockedChange={()=>{}}/>)}
 {historyControls}
 {preview&&!readonly&&<section aria-label="基金声明确认预览"><h3>核对原文与范围</h3><WorkspaceRecordFields rows={[["所属账户",accountName(preview.file.profile_id)]]}/><details className="fund-source-identifiers"><summary>声明配置标识</summary><WorkspaceRecordFields rows={[["配置版本",preview.file.profile_id],["账户",view.files.find(a=>a.file.profile_id===preview.file.profile_id)?.account_reference??"待核对"]]}/></details><Evidence file={preview.file} request={request}/><label><input style={{width:"auto",minHeight:0}} type="checkbox" checked={confirmed} disabled={busy||Boolean(pending)} onChange={e=>setConfirmed(e.target.checked)}/>已核对原文、范围和日期，明确确认此基金声明</label><WorkspaceFormActions><button disabled={busy||Boolean(pending)||!confirmed} onClick={()=>void run({action:"fund_confirm",token:preview.token,confirmed})}>明确确认基金声明</button><button disabled={busy||Boolean(pending)} onClick={async()=>{await run({action:"fund_cancel"});setPreview(null)}}>取消基金声明预览</button></WorkspaceFormActions></section>}
 {view.files.map(i=><details key={i.file.id} aria-label={"基金资料 "+i.file.id}>
 <summary>{i.file.name} · {i.receipt?"已确认":"仅归档"}</summary><WorkspaceRecordFields rows={[["所属账户",accountName(i.file.profile_id)]]}/><details className="fund-source-identifiers"><summary>声明配置标识</summary><WorkspaceRecordFields rows={[["配置版本",i.file.profile_id],["账户",i.account_reference]]}/></details>
 <Evidence file={i.file} request={request} cost={i.cost_comparison}/>
 {i.receipt?<><p>当时对账：{outcome(i.receipt.report)} · 确认 {pendingTime(String(i.receipt.confirmed_ms))}</p><p>当前只读对账：{i.current?outcome(i.current):"未知"}</p><details className="fund-source-identifiers"><summary>对账指纹与算法</summary><WorkspaceRecordFields rows={[["当时来源指纹",i.receipt.report.input_fingerprint],["当前投影及成本核对指纹",i.current?.input_fingerprint??"未读取"],["份额投影算法",i.current?.projection?.projection?.version??i.current?.projection?.version??"fund-moving-average-v1"]]}/></details>
 {i.valuation&&<section aria-label={"基金资料时点估值 "+i.file.id}><h4>上次读取的资料时点估值</h4><p>使用当前已保存的确认来源和订单重评历史业务时点，不是当时已知快照。晚到同日期冲突可使重读结果 未知；旧确认收据保持原样。</p><p>独立基金份额价值，不含平台现金、在途现金或普通账本现金；资产去重和现金归属待核对，不能直接作为账户总资产。</p><p>确认来源口径计算值：{i.valuation.confirmed_value??"未知"} {i.file.parsed?.currency} · 估算值：{i.valuation.estimated_value??"未知"} {i.file.parsed?.currency}</p><p>来源声明{ i.file.parsed?.status==="estimated"?"估算":"已确认"}，外部未验证；基金类型未核验。份额截止 {i.file.parsed?.as_of_ms} · 目标净值日期 {i.file.parsed?.nav_date_ms} · 披露日期 {i.file.parsed?.disclosure_date_ms} · 采集 {i.file.received_ms}（UTC毫秒）。历史日期不会替换为今天；QDII不得将此值视为当天确认总值。</p><p>截止时点未确认订单 {i.valuation.pending_orders} · {i.valuation.reason?"未知原因："+(reconciliationReasons[i.valuation.reason]??"缺少可核对来源，须复核"):"仅按已核对份额与所选日期净值计算，不表示实时账户资产"}</p><p>来源或订单变化后请重新读取基金平台与资料历史。</p><details className="fund-source-identifiers"><summary>估值读取标识</summary><WorkspaceRecordFields rows={[["读取指纹",i.valuation.input_fingerprint],["原原因标识",i.valuation.reason??"无"]]}/></details></section>}</>:<p>未确认资料不参与对账。</p>}
 {!readonly&&!i.receipt&&!i.file.issues.length&&<button disabled={busy||Boolean(pending)} onClick={()=>void run({action:"fund_prepare",file_id:i.file.id})}>预览此基金声明</button>}</details>)}</>}{message&&<p role="status">{message}</p>}</details>
}
