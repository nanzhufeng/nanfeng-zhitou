import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {workspaceSourceIsVisible} from './useWorkspaceSourceReading';
import {useContext,useEffect,useLayoutEffect,useRef,useState} from 'react';
import {sameFundDraft} from './fundDraftReceipt';
import {checkedCashPage,checkedCashItem,checkedCashPreview,cashReceiptMatches} from './fundCashIntegrity';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {FundCashComparison,fundCashUtc} from './FundCashComparison';
import {FundWorkspaceContext} from './FundAssetWorkspace';
import {useMobileBack} from './mobileBack';
import './fund-account-cash-layout.css';
import {useJournalDraft} from './JournalDraftState';
import {fundOriginalResult} from './fundOriginalResult';
import type {Account,LedgerResponse} from './Ledger';
export type Comparison={status:'matched';derived:string}|{status:'difference';derived:string;stated:string;difference:string}|{status:'unknown';reason:string};
type Draft={profile_id:string;account_reference:string;original_id:string;original_sha256:string;cash_account:string;currency:string;amount:string;cutoff_ms:string;basis:'settled_cash';locator:string;mapping_reason:string};
export type CashPreview={id:string;draft:Draft;owner:string;reviewed_ms:string;cash_known_seq:string;trade_known_rowid:string;ledger_fingerprint:string;algorithm:string;comparison:Comparison};
export type CashReceipt={id:string;context:{owner:string;account:string;currency:string};amount:string;effective_ms:string;recorded_ms:string;confidence:string;evidence:{source:string;raw:number[];natural_key:string;version:string}};
export type CashItem={receipt:CashReceipt;frozen:CashPreview;current:Comparison;current_ledger_fingerprint:string};
export type CashPage={rows:CashItem[];next_before:string|null};
type Receipt=CashReceipt;type Item=CashItem;type Page=CashPage;
type CashResponse=LedgerResponse&{fund_account_cash_preview?:CashPreview;fund_account_cash_receipt?:Receipt;fund_account_cash_page?:Page;fund_account_cash_lookup?:{complete:boolean;item:Item|null}};
type Original={id:string;document_sha256:string;scope:{owner:string;profile_id:string;account_reference:string};[key:string]:unknown};
export function FundAccountCash({profile,readonly,disabled,request,onDirtyChange,onLockedChange,onReviewCash}:{profile:{id:string;account_reference:string;enabled:boolean};readonly:boolean;disabled:boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;onDirtyChange:(v:boolean)=>void;onLockedChange:(v:boolean)=>void;onReviewCash?:(account:string)=>void}){
 const [accounts,setAccounts]=useState<Account[]>([]),[originals,setOriginals]=useState<{id:string;sha256:string;label:string}[]>([]),[offset,setOffset]=useState<number|null>(null);
 const [original,setOriginal]=useState<Original|null>(null),[account,setAccount]=useState(''),[amount,setAmount]=useState(''),[cutoff,setCutoff]=useState(''),[locator,setLocator]=useState(''),[reason,setReason]=useState('');
 const [preview,setPreview]=useState<CashPreview|null>(null),[reviewed,setReviewed]=useState(false),[pending,setPending]=useState<CashPreview|null>(null),[working,setWorking]=useState(false),[message,setMessage]=useState('');
 const [page,setPage]=useState<Page|null>(null),[cursors,setCursors]=useState<(string|null)[]>([null]);
 const [historyIds,setHistoryIds]=useState<string[][]>([]);
 const dirty=Boolean(amount||cutoff||locator||reason||preview||pending);
 useJournalDraft(dirty,working||Boolean(pending),'账户现金来源草稿','funds');
 useEffect(()=>{onDirtyChange(dirty)},[dirty,onDirtyChange]);
 useEffect(()=>{onLockedChange(working||Boolean(pending));return()=>onLockedChange(false)},[working,pending,onLockedChange]);
 const blocked=disabled||working||Boolean(pending),cash=accounts.find(a=>a.id===account);
 const workspace=useContext(FundWorkspaceContext),active=!workspace||workspace.activeSection===undefined||workspace.activeSection==='reconciliation';
 const root=useRef<HTMLDetailsElement>(null),reader=useRef<HTMLElement>(null),[reading,setReading]=useState(false);
 const sourceScope=JSON.stringify([profile.id,profile.account_reference,readonly,account,original?.id??null]),previousScope=useRef(sourceScope);
 const origin=useRef<{scroll:number;focus:HTMLButtonElement}|null>(null),returning=useRef(false);
 function returnFromOriginal(){returning.current=true;setReading(false);}
 useMobileBack(active&&reading&&Boolean(original),returnFromOriginal,90,()=>active&&reading&&Boolean(original)&&workspaceSourceIsVisible(root.current));
 useLayoutEffect(()=>{
  if(!active||previousScope.current!==sourceScope){previousScope.current=sourceScope;origin.current=null;returning.current=false;if(reading)setReading(false);return;}
  const main=root.current?.closest<HTMLElement>('.investment-main');if(!main)return;
  if(reading){const element=reader.current;if(element){const top=main.querySelector('.investment-topbar')?.getBoundingClientRect().bottom??main.getBoundingClientRect().top;main.scrollTop+=element.getBoundingClientRect().top-top-16;element.querySelector<HTMLElement>('.workspace-section-heading h2')?.focus({preventScroll:true});}return;}
  if(!returning.current)return;returning.current=false;const previous=origin.current;origin.current=null;if(!previous)return;main.scrollTop=previous.scroll;if(previous.focus.isConnected&&!previous.focus.closest('[hidden]'))previous.focus.focus({preventScroll:true});
 },[active,reading,sourceScope]);
 function revoke(){setPreview(null);setReviewed(false)}
 function clear(){setAmount('');setCutoff('');setLocator('');setReason('');revoke();setPending(null)}
 async function readChoices(next=0){setWorking(true);setMessage('');try{
  const a=await request({action:'accounts'});if(!Array.isArray(a.accounts))throw Error('现金账户未返回');setAccounts(a.accounts);
  const r=await request({action:'fund_originals',profile_id:profile.id,offset:next});if(!r.fund_originals||r.fund_originals.rows.length>30)throw Error('原件清单未完整返回');
  setOriginals(r.fund_originals.rows);setOffset(r.fund_originals.next_offset);
 }catch(e){setMessage(String(e))}finally{setWorking(false)}}
 async function selectOriginal(id:string){revoke();setOriginal(null);if(!id)return;setWorking(true);try{
  const choice=originals.find(o=>o.id===id),r=await request({action:'fund_original_candidate',profile_id:profile.id,original_id:id});const o=fundOriginalResult(r) as Original|null;
  if(!choice||!o||o.id!==id||o.document_sha256!==choice.sha256||o.scope.profile_id!==profile.id||o.scope.account_reference!==profile.account_reference)throw Error('原件身份、账户或SHA不符');setOriginal(o);
 }catch(e){setMessage(String(e))}finally{setWorking(false)}}
 async function history(before:string|null=null,back=false){setWorking(true);setMessage('');try{
  if(!cash)throw Error('请明确选择现金账户');const r=await request({action:'fund_account_cash_page',account,before}) as CashResponse,p=checkedCashPage(r.fund_account_cash_page,account,cash.currency,before&&!back?historyIds.flat():[]);
  if(p.next_before&&(p.next_before===before||!back&&cursors.includes(p.next_before)))throw Error('现金历史分页范围或游标无效');
  setPage(p);setCursors(back?cursors.slice(0,-1):before?[...cursors,before]:[null]);setHistoryIds(back?historyIds.slice(0,-1):before?[...historyIds,p.rows.map(i=>i.receipt.id)]:[p.rows.map(i=>i.receipt.id)]);
 }catch(e){setMessage('现金历史读取失败：'+String(e))}finally{setWorking(false)}}
 async function prepare(){revoke();setWorking(true);setMessage('');try{
  const ms=Date.parse(cutoff+'Z');if(!cash||!original||!Number.isSafeInteger(ms))throw Error('请选择精确原件、现金账户并填写完整UTC截止');
  const draft:Draft={profile_id:profile.id,account_reference:profile.account_reference,original_id:original.id,original_sha256:original.document_sha256,cash_account:account,currency:cash.currency,amount,cutoff_ms:String(ms),basis:'settled_cash',locator,mapping_reason:reason};
  const r=await request({action:'fund_account_cash_prepare',draft}) as CashResponse,p=checkedCashPreview(r.fund_account_cash_preview);
  if(!sameFundDraft(p.draft,draft)||p.owner!==original.scope.owner)throw Error('未返回本次同身份完整现金来源预览');setPreview(p);
 }catch(e){setMessage('预览失败，输入保留：'+String(e))}finally{setWorking(false)}}
 async function confirm(){if(!preview||!reviewed)return;const p=preview;setWorking(true);setPending(p);try{
  const r=await request({action:'fund_account_cash_confirm',preview:p,confirmed:true}) as CashResponse;
  if(!cashReceiptMatches(r.fund_account_cash_receipt,p))throw Error('未取得本次精确确认收据');clear();setMessage('现金来源已确认；未新增现金事件。');
 }catch(e){setMessage('写入结果未确定，输入保留，请精确核对：'+String(e))}finally{setWorking(false)}}
 async function recover(){if(!pending)return;setWorking(true);try{
  const r=await request({action:'fund_account_cash_by_id',account:pending.draft.cash_account,id:pending.id}) as CashResponse,l=r.fund_account_cash_lookup;
  if(!l||l.complete!==true||l.item===undefined)throw Error('精确核对未完整返回');
  if(l.item!==null){const item=checkedCashItem(l.item,pending.draft.cash_account,pending.draft.currency);if(!sameFundDraft(item.frozen,pending)||!cashReceiptMatches(item.receipt,pending))throw Error('同ID内容或账户不一致');clear();setMessage('精确来源已保存，未重复提交。');setPage({rows:[item],next_before:null});setCursors([null]);setHistoryIds([[item.receipt.id]]);}
  else{setPending(null);revoke();setMessage('完整精确核对确认本次来源尚未保存，输入保留；请重新预览。')}
 }catch(e){setMessage('核对失败，继续锁定：'+String(e))}finally{setWorking(false)}}
 return <details ref={root} className="fund-account-cash workspace-form-layout" aria-label="账户原件现金审阅" onToggle={event=>{if(!event.currentTarget.open){origin.current=null;returning.current=false;setReading(false)}}}><summary>账户原件现金审阅与历史</summary>
 <div className="fund-cash-controller" hidden={reading}>
  <p>明确抄录账户原件中的已结算现金。单基金成本、市值、可用额度和未确认申请不能当现金；来源确认不记账。</p>
  <WorkspaceRecordFields rows={[["来源账户",profile.account_reference]]}/>
  <WorkspaceFormActions><button type="button" disabled={blocked} onClick={()=>void readChoices()}>读取现金账户与原件</button>{offset!==null&&<button type="button" disabled={blocked} onClick={()=>void readChoices(offset)}>读取更早现金来源原件</button>}</WorkspaceFormActions>
  <WorkspaceFormSection title="账户与原件"><label>对应现金账户<select aria-label="对应现金账户" disabled={blocked||dirty} value={account} onChange={e=>{setAccount(e.target.value);setPage(null);setCursors([null]);revoke()}}><option value="">请明确选择，不自动映射</option>{accounts.map(a=><option key={a.id} value={a.id}>{a.label} · {a.currency} · {a.id}</option>)}</select></label>
   {!readonly&&profile.enabled&&<label>现金来源原件<select aria-label="现金来源原件" disabled={blocked} value={original?.id??''} onChange={e=>void selectOriginal(e.target.value)}><option value="">选择并查阅精确原件</option>{originals.map(o=><option key={o.id} value={o.id}>{o.label} · {o.id}</option>)}</select></label>}
   {original&&<WorkspaceFormActions><button type="button" disabled={disabled||working} onClick={event=>{origin.current={scroll:root.current?.closest('.investment-main')?.scrollTop??0,focus:event.currentTarget};returning.current=false;setReading(true)}}>查看现金来源原件</button></WorkspaceFormActions>}
  </WorkspaceFormSection>
  <details className="fund-cash-source-metadata"><summary>原件与配置标识</summary><WorkspaceRecordFields rows={[["配置标识",profile.id],["现金账户标识",account||'尚未选择'],["原件标识",original?.id??'尚未选择'],["原件SHA-256",original?.document_sha256??'尚未读取']]}/></details>
  {!readonly&&profile.enabled&&<><section className="fund-cash-content-fields"><WorkspaceFormSection title="已结算现金与依据">
   <label>来源已结算现金 · {cash?.currency??'待选币种'}<input aria-label="来源已结算现金" disabled={blocked} value={amount} onChange={e=>{revoke();setAmount(e.target.value)}}/></label>
   <label>现金业务截止（UTC）<WorkspaceDateTimeField type="datetime-local" step="0.001" aria-label="现金业务截止（UTC）" disabled={blocked} value={cutoff} onChange={e=>{revoke();setCutoff(e.target.value)}}/></label>
   <label className="fund-cash-wide">现金原文定位<input aria-label="现金原文定位" disabled={blocked} value={locator} onChange={e=>{revoke();setLocator(e.target.value)}}/></label>
   <label className="fund-cash-wide">现金账户对应理由<input aria-label="现金账户对应理由" disabled={blocked} value={reason} onChange={e=>{revoke();setReason(e.target.value)}}/></label>
  </WorkspaceFormSection></section><WorkspaceFormActions><button type="button" disabled={blocked||!cash||!original||!amount||!cutoff||!locator||!reason} onClick={()=>void prepare()}>预览账户现金来源</button></WorkspaceFormActions>
  {preview&&<section aria-label="现金来源确认预览"><FundCashComparison title="预览核对" value={preview.comparison} currency={preview.draft.currency} stated={preview.draft.amount}/>
   <WorkspaceRecordFields rows={[["现金业务截止",fundCashUtc(preview.draft.cutoff_ms)],["原文定位",preview.draft.locator],["账户对应理由",preview.draft.mapping_reason]]}/>
   <details className="fund-cash-source-metadata"><summary>当时账本与来源记录</summary><WorkspaceRecordFields rows={[["当时账本指纹",preview.ledger_fingerprint],["算法",preview.algorithm],["审阅时点",fundCashUtc(preview.reviewed_ms)]]}/></details>
   <label className="review-check"><input aria-label="明确核对现金来源" type="checkbox" checked={reviewed} disabled={blocked} onChange={e=>setReviewed(e.target.checked)}/>已查阅原件，核对已结算口径、截止、币种和账户对应，明确确认</label>
   <WorkspaceFormActions><button type="button" disabled={blocked||!reviewed} onClick={()=>void confirm()}>明确确认账户现金来源</button><button type="button" disabled={blocked} onClick={revoke}>取消现金来源预览</button></WorkspaceFormActions>
  </section>}</>}
  <WorkspaceFormActions>{pending&&<button type="button" disabled={disabled||working} onClick={()=>void recover()}>核对本次现金来源写入</button>}<button type="button" disabled={blocked||!cash} onClick={()=>void history()}>读取账户现金来源历史</button></WorkspaceFormActions>
  {page&&<section aria-label="现金来源历史"><p>本页 {page.rows.length} 条 · 每页最多30条</p><WorkspaceFormActions>{cursors.length>1&&<button type="button" disabled={blocked} onClick={()=>void history(cursors[cursors.length-2],true)}>返回较新现金来源</button>}{page.next_before&&<button type="button" disabled={blocked} onClick={()=>void history(page.next_before)}>读取更早现金来源</button>}</WorkspaceFormActions>
   {page.rows.map(i=><details className="fund-cash-history-item" key={i.receipt.id}><summary>来源 {i.receipt.amount} {i.receipt.context.currency} · 截止 {fundCashUtc(i.receipt.effective_ms)}</summary>
    <WorkspaceRecordFields rows={[["原文定位",i.frozen.draft.locator],["账户对应理由",i.frozen.draft.mapping_reason],["审阅时点",fundCashUtc(i.frozen.reviewed_ms)]]}/>
    <FundCashComparison title="当时核对" value={i.frozen.comparison} currency={i.receipt.context.currency} stated={i.receipt.amount}/><FundCashComparison title="当前核对" value={i.current} currency={i.receipt.context.currency} stated={i.receipt.amount}/>
    <details className="fund-cash-source-metadata"><summary>账本与原件来源记录</summary><WorkspaceRecordFields rows={[["不可变来源ID",i.receipt.id],["原件标识",i.frozen.draft.original_id],["原件SHA-256",i.frozen.draft.original_sha256],["当时账本指纹",i.frozen.ledger_fingerprint],["当前账本指纹",i.current_ledger_fingerprint],["算法",i.frozen.algorithm]]}/></details><p>当前结果可能含晚录事实，旧确认不被重写。</p>
   </details>)}</section>}
  {!readonly&&onReviewCash&&<WorkspaceFormActions><button type="button" disabled={blocked||dirty||!cash} onClick={()=>cash&&onReviewCash(cash.id)}>进入既有现金事实审阅</button></WorkspaceFormActions>}
  <p>本人校准须在既有账本入口独立填写现金事实、依据和时点，再预览确认；不根据差额自动填单。原件字节关联不证明外部真实性或抄录准确。</p>
  {message&&<p role="status">{message}</p>}
 </div>
 {reading&&original&&<section ref={reader} className="fund-cash-original-reader workspace-record-body" aria-label="现金来源原件阅读"><WorkspaceSectionHeading title="现金来源原件" backLabel="返回现金来源审阅" onBack={returnFromOriginal}/><ResearchDocumentBody kind="original" fact={original} reading/></section>}
 </details>;
}
