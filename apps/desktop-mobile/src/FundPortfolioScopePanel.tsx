import {FundCalendarEvidenceForm} from './FundCalendarEvidenceForm';
import {ScopePrincipalForm} from './ScopePrincipalForm';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {SavedFoundationRecord} from './FoundationHistory';
import './fund-scope-layout.css';
import {useEffect,useLayoutEffect,useRef,useState} from "react";
import {useJournalDraft} from "./JournalDraftState";
import {sameFundDraft,uniqueFundReceipt} from "./fundDraftReceipt";
import type {LedgerResponse} from "./Ledger";
import {add,neg,exact,exactText} from './mixedFactorsRead';
export type FundGroup={id:string;account:string;catalog:string;fund:string;label:string;fund_code:string;anchor:string;explicit_account:boolean};
export type PortfolioScope={id:string;owner:string;label:string;cash_accounts:string[];groups:FundGroup[];reason:string;confirmed_ms:number};
export type ScopeInventory={cash:{id:string;label:string;currency:string}[];groups:{group:FundGroup;sources:string[]}[];scopes:PortfolioScope[]};
export type ScopePreview={id:string;draft:{label:string;cash_accounts:string[];groups:string[];reason:string};groups:FundGroup[];input_fingerprint:string};
export type FundEvaluation={scope:PortfolioScope;excluded_cash:string[];excluded_groups:string[];nav_max_age_ms:number;rows:{group:FundGroup;sources:string[];currency:string|null;confirmed_shares:string|null;value:string|null;pending_distribution?:{amount:string;pending:unknown[];consumed:string[]};nav:{state:string;observation_id?:string;nav?:string;nav_date_ms?:number;disclosure_date_ms?:number;collected_ms?:number;reason?:string};converted:{amount:string|null;rate:string|null;issue:string|null}|null;issues:{code:string;order:string|null;known_amount:string|null}[]}[]};
function checkedScopeInventory(inventory:ScopeInventory|null|undefined):ScopeInventory{
 const text=(value:unknown)=>typeof value==='string';
 const group=(value:FundGroup)=>value&&['id','account','catalog','fund','label','fund_code','anchor'].every(key=>text(value[key as keyof FundGroup]))&&typeof value.explicit_account==='boolean';
 if(!inventory||!Array.isArray(inventory.cash)||!Array.isArray(inventory.groups)||!Array.isArray(inventory.scopes)||
  !inventory.cash.every(row=>row&&text(row.id)&&text(row.label)&&text(row.currency))||
  !inventory.groups.every(row=>row&&group(row.group)&&Array.isArray(row.sources)&&row.sources.every(text))||
  !inventory.scopes.every(row=>row&&text(row.id)&&text(row.owner)&&text(row.label)&&text(row.reason)&&Number.isSafeInteger(row.confirmed_ms)&&Array.isArray(row.cash_accounts)&&row.cash_accounts.every(text)&&Array.isArray(row.groups)&&row.groups.every(group)))
  throw new Error('统计范围历史不完整，保留原预览并重新核对。');
 return inventory;
}
// Cancellation is established by a complete history without a published version.
function checkedScopeCancellation(response:LedgerResponse,token:unknown){
 const inventory=checkedScopeInventory(response.summary_scope_inventory);
 if(response.summary_scope!=null||inventory.scopes.some(row=>row.id===token))
  throw new Error('范围取消存在已发布冲突，请核对原统计范围预览。');
}
export function FundPortfolioScopePanel({onProtectionChange,readonly,scopeId,onSelect,request,initialInventory,receiptAccounts,active=false,embedded=false,onDraftChange}:{onProtectionChange?:(value:boolean)=>void;readonly:boolean;scopeId:string;onSelect:(id:string)=>void;request:(r:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;initialInventory?:ScopeInventory|null;receiptAccounts?:{ids:string[];revision:number}|null;active?:boolean;embedded?:boolean;onDraftChange?:(dirty:boolean)=>void}){
 const [inventory,setInventory]=useState<ScopeInventory|null>(null),[cash,setCash]=useState<string[]>([]),[groups,setGroups]=useState<string[]>([]),[label,setLabel]=useState(""),[reason,setReason]=useState(""),[preview,setPreview]=useState<ScopePreview|null>(null),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState("");
 const [uncertain,setUncertain]=useState(false),[principalDirty,setPrincipalDirty]=useState(false),[calendarDirty,setCalendarDirty]=useState(false);
 const mutatingRequest=useRef(false);
 useLayoutEffect(()=>()=>onProtectionChange?.(false),[]);
 useLayoutEffect(()=>{onProtectionChange?.(busy&&mutatingRequest.current||Boolean(preview)||uncertain)});
 const scopeLocked=principalDirty||calendarDirty||busy||uncertain;
 useEffect(()=>{onDraftChange?.(scopeLocked)},[scopeLocked,onDraftChange]);
 useEffect(()=>()=>onDraftChange?.(false),[onDraftChange]);
 useJournalDraft(Boolean(cash.length||groups.length||label||reason||preview||confirmed||uncertain),uncertain,'统计范围',embedded?'funds':'portfolio');
 const principalScope=useRef(scopeId);principalScope.current=scopeId;
 const details=useRef<HTMLDetailsElement|null>(null);
 const handledReceipt=useRef(0);
 useEffect(()=>{if(active&&!scopeId&&details.current)details.current.open=true},[active,scopeId]);
 const shownInventory=inventory??initialInventory??null;
 const accountLabel=(id:string)=>shownInventory?.cash.find(account=>account.id===id)?.label??'已声明账户';
 const receiptIds=receiptAccounts?.ids.filter(id=>shownInventory?.cash.some(account=>account.id===id))??[];
 const selectedScope=shownInventory?.scopes.find(scope=>scope.id===scopeId);
 useEffect(()=>{
  if(!receiptAccounts||!shownInventory||handledReceipt.current===receiptAccounts.revision)return;
  handledReceipt.current=receiptAccounts.revision;
  if(!scopeId)setCash(receiptAccounts.ids.filter(id=>shownInventory.cash.some(account=>account.id===id)));
 },[receiptAccounts,shownInventory,scopeId]);
 function savedScope(i:ScopeInventory,p:ScopePreview){const row=uniqueFundReceipt(i.scopes,row=>row.id===p.id);return row&&sameFundDraft({label:row.label,cash_accounts:row.cash_accounts,groups:row.groups,reason:row.reason},{label:p.draft.label,cash_accounts:p.draft.cash_accounts,groups:p.groups,reason:p.draft.reason})?row:null}
 function clearScope(){setCash([]);setGroups([]);setLabel("");setReason("");setPreview(null);setConfirmed(false);setUncertain(false)}
 async function run(op:Record<string,unknown>){
  if(principalDirty&&(op.action==="summary_scope_prepare"||op.action==="summary_scope_finish")){setError("请先完成本金核对或清空本金草稿，再修改统计范围。");return}
  if(uncertain&&op.action!=="summary_scope_view"){setError("统计范围写入结果未确定，请先核对原预览。");return}
  mutatingRequest.current=op.action!=="summary_scope_view";if(mutatingRequest.current)onProtectionChange?.(true);
  setBusy(true);setError("");try{
   const r=await request(op);if(!r)throw new Error("统计范围回包未返回");
   if(op.action==="summary_scope_finish"&&!op.publish)checkedScopeCancellation(r,op.token);
   if(r.summary_scope_inventory)setInventory(checkedScopeInventory(r.summary_scope_inventory));
   if(r.summary_scope_preview){setPreview(r.summary_scope_preview);setConfirmed(false)}
   if(op.action==="summary_scope_finish"){
    if(op.publish){const read=await request({action:"summary_scope_view"});const readInventory=read?.summary_scope_inventory?checkedScopeInventory(read.summary_scope_inventory):null;const saved=preview&&readInventory&&savedScope(readInventory,preview);if(!saved)throw new Error("正常重读未取得唯一且内容一致的统计范围");setInventory(read!.summary_scope_inventory!);clearScope();onSelect(saved.id)}
    else {setPreview(null);setConfirmed(false)}
   }
   return r;
  }catch(e){if(op.action==="summary_scope_finish")setUncertain(true);setError(String(e))}finally{setBusy(false)}
 }
 async function recover(){if(!preview)return;const r=await run({action:"summary_scope_view"});if(!r?.summary_scope_inventory)return;const saved=savedScope(r.summary_scope_inventory,preview);
  if(saved){clearScope();onSelect(saved.id)}
  else if(r.summary_scope_inventory.scopes.some(row=>row.id===preview.id))setError("同一统计范围ID内容或唯一性不一致，继续锁定。");
  else {setUncertain(false);setPreview(null);setConfirmed(false);setError("正常重读未找到原范围，输入保留，请重新预览并审阅。")}
 }
 function edit(){if(uncertain||busy)return;if(preview){void run({action:"summary_scope_finish",token:preview.id,publish:false,confirmed:false});return}setConfirmed(false)}
 const toggle=(list:string[],id:string)=>list.includes(id)?list.filter(v=>v!==id):[...list,id];
 return <details ref={details} className={`fund-scope-workspace workspace-form-layout ${embedded?'fund-scope-mapping':''}`} open={embedded||undefined} aria-label="统计范围映射"><summary hidden={embedded}>选择并审阅统计范围</summary>
 {uncertain&&<section className="scope-recovery" role="alert"><p>统计范围写入结果未确定。</p><WorkspaceFormActions><button type="button" disabled={busy} onClick={()=>void recover()}>核对原统计范围预览</button></WorkspaceFormActions></section>}
 <details className="scope-rules"><summary>范围规则</summary><p>仅将本人明确选择的现金与证券账户、基金持仓计入总览；没有基金也可以只选账户，保存后仍须逐笔核对收益现金流。同一精确基金持仓的多份声明只作证据，份额计一次；不同真实账户分别计入。暂不合并跨平台别名或不同份额代码。</p></details>
 {receiptAccounts&&<p role="status">来自本次文件确认回执的账户：{receiptIds.length?receiptIds.map(id=>shownInventory?.cash.find(account=>account.id===id)?.label??id).join("、"):"当前范围目录尚未列出这些账户"}。{selectedScope?receiptIds.some(id=>!selectedScope.cash_accounts.includes(id))?"当前已确认统计范围未包含全部上述账户；请核对范围版本。":"当前范围包含上述账户；仍须核对其他账户与基金覆盖。":"仅预选账户草稿；须本人核对范围、预览并确认保存，才可审阅范围收益。"}</p>}
 <WorkspaceFormActions><button disabled={busy||uncertain} onClick={()=>void run({action:"summary_scope_view"})}>读取全部可选账户与持仓</button></WorkspaceFormActions>
 {shownInventory&&<>
  <WorkspaceFormSection title="使用已确认范围"><label>已确认的统计范围<select aria-label="已确认统计范围" value={scopeId} disabled={busy||uncertain||Boolean(preview)||principalDirty||calendarDirty} onChange={e=>{edit();onSelect(e.target.value)}}><option value="">全部现金与证券（不含基金）</option>{shownInventory.scopes.map(s=><option key={s.id} value={s.id}>{s.label}</option>)}</select></label></WorkspaceFormSection>
  {selectedScope&&!readonly&&<FundCalendarEvidenceForm key={'calendar:'+selectedScope.id} groups={selectedScope.groups} request={request} onDraftChange={setCalendarDirty} onSaved={()=>{if(principalScope.current===selectedScope.id)onSelect(selectedScope.id)}}/>}
  {calendarDirty&&<p>日期证据草稿尚未确认，完成核对或清空草稿后可切换范围。</p> }
  {principalDirty&&<p>本金草稿尚未确认，完成核对或清空草稿后可切换范围。</p>}
  {selectedScope&&!readonly&&<ScopePrincipalForm key={selectedScope.id} scopeId={selectedScope.id} onDraftChange={setPrincipalDirty} onSaved={()=>{if(principalScope.current===selectedScope.id)onSelect(selectedScope.id)}} request={request}/>}
  {!readonly&&<>
   <WorkspaceFormSection title="范围名称与依据"><label>范围名称<input aria-label="统计范围名称" value={label} disabled={busy||uncertain||Boolean(preview)} onChange={e=>{edit();setLabel(e.target.value)}}/></label><label>账户及份额类别核对理由<input aria-label="统计范围核对理由" value={reason} disabled={busy||uncertain||Boolean(preview)} onChange={e=>{edit();setReason(e.target.value)}}/></label></WorkspaceFormSection>
   <fieldset className="scope-choice-group"><legend>计入的现金与证券账户</legend>{!shownInventory.cash.length&&<p>暂无可选现金或证券账户。</p>}<div className="scope-choice-list">{shownInventory.cash.map(c=><label key={c.id}><input type="checkbox" aria-label={"范围现金 "+c.id} checked={cash.includes(c.id)} disabled={busy||uncertain||Boolean(preview)} onChange={()=>{edit();setCash(toggle(cash,c.id))}}/><span>{c.label} · {c.currency}</span></label>)}</div></fieldset>
   <fieldset className="scope-choice-group"><legend>计入的精确基金持仓</legend>{!shownInventory.groups.length&&<p>暂无可选基金持仓。</p>}<div className="scope-choice-list">{shownInventory.groups.map(({group:g,sources})=><label key={g.id}><input type="checkbox" aria-label={"范围基金 "+g.id} checked={groups.includes(g.id)} disabled={busy||uncertain||Boolean(preview)||!g.explicit_account} onChange={()=>{edit();setGroups(toggle(groups,g.id))}}/><span>{g.label} · {g.fund_code}<small>{accountLabel(g.account)} · {sources.length} 份来源{!g.explicit_account&&" · 归属待核实，暂不计入"}</small></span></label>)}</div></fieldset>
   <WorkspaceFormActions><button disabled={busy||uncertain||Boolean(preview)||principalDirty||calendarDirty||!label.trim()||!reason.trim()||cash.length+groups.length===0} onClick={()=>void run({action:"summary_scope_prepare",draft:{label,cash_accounts:cash,groups,reason}})}>预览所选统计范围</button></WorkspaceFormActions>
  </>}
  {preview&&!readonly&&<section className="scope-preview" aria-label="统计范围确认预览"><h4>{preview.draft.label}</h4><WorkspaceRecordFields rows={[["现金与证券账户",preview.draft.cash_accounts.map(id=>shownInventory.cash.find(c=>c.id===id)?.label??'账户名称未提供').join("、")||"未选择"],["核对理由",preview.draft.reason]]}/><div className="scope-preview-groups">{preview.groups.map(g=><article key={g.id}><h5>{g.label} · {g.fund_code}</h5><p>{accountLabel(g.account)}</p></article>)}</div><p>未选择的资产不在本次覆盖范围，保存映射不更改余额。</p><details><summary>范围标识与来源指纹</summary><WorkspaceRecordFields rows={[["范围",preview.id],["来源指纹",preview.input_fingerprint]]}/></details><label className="review-check"><input type="checkbox" checked={confirmed} disabled={busy||uncertain} onChange={e=>setConfirmed(e.target.checked)}/>已核对真实账户、份额类别及去重范围</label><WorkspaceFormActions><button disabled={busy||uncertain||!confirmed} onClick={()=>void run({action:"summary_scope_finish",token:preview.id,publish:true,confirmed})}>确认保存统计范围</button><button disabled={busy||uncertain} onClick={edit}>取消范围预览</button></WorkspaceFormActions></section>}
 </>}
 {shownInventory&&<details className="scope-source-references"><summary>账户与持仓来源</summary>{shownInventory.cash.map(account=><article key={account.id}><WorkspaceRecordFields rows={[["账户名称",account.label],["账户标识",account.id],["币种",account.currency]]}/></article>)}{shownInventory.groups.map(({group,sources})=><article key={group.id}><h5>{group.label}</h5><WorkspaceRecordFields rows={[["持仓",group.id],["账户",group.account],["来源",sources.join("、")]]}/></article>)}</details>}
 <div className="scope-feedback" aria-live="polite">{error&&<p role="status">{error.replace(/^Error:\s*/,"")}</p>}</div>
 </details>;
}

const reasons:Record<string,string>={unconfirmed_order_at_cutoff:"截止内订单尚未确认",missing_settlement_at_cutoff:"截止内缺少结算链接",settlement_after_business_cutoff:"结算尚未到业务截止",settlement_cash_revised_or_unknown_at_cutoff:"同截止现金链接已冲正或不可知",conflicting_statement_shares:"来源份额冲突",statement_shares_difference:"来源份额与已确认订单不符",statement_projection_unknown:"缺少独立确认的交易或期初持仓，来源份额不能直接算作组合持仓",no_confirmed_statement_at_cutoff:"缺少该截止的确认声明",missing_statement_at_cutoff:"该截止没有声明",conflicting_currency:"来源币种冲突",conflicting_official_nav:"同日期净值冲突",missing_nav:"缺少有效净值",missing_currency:"基金币种资料缺失",invalid_observation:"基金净值观察无效",invalid_as_of:"基金净值截止时点无效",nav_outside_effective_window:"净值过期或在未来",estimated_nav_not_complete:"估算净值不能构成完整总额",projection_not_ready:"缺少独立确认的交易或期初持仓，基金价值保持 未知",direct_fx_missing:"缺少直接汇率来源",fx_conflict:"汇率来源冲突",inverse_fx_not_available:"不支持反向推导汇率",fx_quality_not_strict:"汇率质量未达严格要求",fx_expired:"汇率已过期",fx_market_context_unknown:"汇率市场日期未知",fx_context_invalid_or_duplicate:"汇率市场上下文无效或重复",fx_nontrading_or_unknown_day:"汇率日期不是已确认交易日",fx_timezone_not_supported:"汇率时区不受支持",fx_context_conflict:"汇率市场上下文冲突",fx_market_date_mismatch:"汇率市场日期不匹配",explicit_fx_path_ambiguous:"显式汇率路径不唯一",explicit_fx_path_inverse_not_available:"显式汇率路径要求反向推导",explicit_fx_path_leg_unavailable:"显式汇率路径缺少有效一段",invalid_explicit_fx_path:"显式汇率路径无效"};
const navStates:Record<string,string>={official:"来源声明为已披露净值（外部未核验）",estimate:"估算净值，不构成完整总额",unknown:"净值未知，须复核"};
export const statusText=(code:string)=>reasons[code]??"来源状态未识别，须复核";
export function FundPortfolioRows({value,currency}:{value:FundEvaluation;currency:string}){
 return <section className="fund-scope-reading" aria-label="范围内基金分项"><h4>范围内基金分项 · {value.scope.label}</h4><p>{value.scope.reason}</p><p>未计入 {value.excluded_cash.length} 个现金账户、{value.excluded_groups.length} 个基金持仓；不代表完整个人资产。</p>
  {value.rows.length===0&&<p role="status">当前范围未纳入基金持仓；范围金额不代表基金为零或资料完整。</p>}
  <div className="fund-scope-holdings">{value.rows.map(r=><article key={r.group.id}><h4>{r.group.label} · {r.group.fund_code}</h4><p>{r.sources.length} 份证据只计一份持仓。</p>
   <WorkspaceRecordFields rows={[["确认份额",r.confirmed_shares??"未知"],["来源净值",r.nav.nav??"未知"],["份额估值",`${r.value===null?'未知':r.pending_distribution?exactText(add(exact(r.value),neg(exact(r.pending_distribution.amount)))):r.value} ${r.currency??"币种未知"}`],["基金端点合计",`${r.value??'未知'} ${r.currency??"币种未知"}`],["报告币换算",`${r.converted?.amount??'未知'} ${currency}`],["净值状态",navStates[r.nav.state]??"净值状态未知，须复核"],["净值日期",r.nav.nav_date_ms?new Date(r.nav.nav_date_ms).toISOString():"未知"],["最长净值时效",`${value.nav_max_age_ms/86400000} 天`]]}/>
   {r.pending_distribution&&<WorkspaceRecordFields rows={[["独立在途净额",`${r.pending_distribution.amount} ${r.currency??"币种未知"}`],["未核销",`${r.pending_distribution.pending.length} 项`],["已内部核销",`${r.pending_distribution.consumed.length} 项`]]}/>}
   <p>净值为来源声明，外部未验证。</p>{r.nav.reason&&<p role="status">净值缺口：{statusText(r.nav.reason)}</p>}{r.issues.map((i,n)=><p role="status" key={n}>{statusText(i.code)}{i.known_amount!==null&&" · 已知来源金额 "+i.known_amount+" "+(r.currency??"币种未知")}</p>)}{r.converted?.issue&&<p role="status">汇率缺口：{statusText(r.converted.issue)}</p>}
   <details><summary>精确持仓与净值来源</summary><WorkspaceRecordFields rows={[["精确账户",r.group.account],["持仓标识",r.group.id],["来源",r.sources.join("、")],["净值采集时点",r.nav.collected_ms==null?"未提供":new Date(r.nav.collected_ms).toISOString()]]}/><SavedFoundationRecord label="完整基金分项记录" record={r}/></details>
  </article>)}</div>
  <details><summary>范围版本与未纳入来源</summary><WorkspaceRecordFields rows={[["范围版本",value.scope.id],["未纳入现金账户",value.excluded_cash.join("、")||"无"],["未纳入基金持仓",value.excluded_groups.join("、")||"无"]]}/></details>
 </section>;
}
