import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './activity-cash-layout.css';
import {useEffect,useRef,useState} from "react";
import type {Account,LedgerResponse} from "./Ledger";
import type {FileSummary} from "./FileFlow";
import {sourceCutoffMillis} from "./reportingUtc";

type Comparison={file_id:string;source_name:string;source_line:number;source_account:string;source_report_date:string;account:string;currency:string;cutoff_ms:number;offset_minutes:number;raw_sha256:string;source_total:string;mapping_evidence:string;status:{status:string;derived?:string;stated?:string;difference?:string;reason?:string}};

export function ActivityCashCompare({file,accounts,revision,request}:{file:FileSummary;accounts:Account[];revision:number;request:(operation:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const rows=file.document.activity_settled_cash??[];
 const [line,setLine]=useState(0),[account,setAccount]=useState(""),[cutoff,setCutoff]=useState(""),[offset,setOffset]=useState(""),[evidence,setEvidence]=useState(""),[confirmed,setConfirmed]=useState(false);
 const [busy,setBusy]=useState(false),[error,setError]=useState(""),[result,setResult]=useState<Comparison|null>(null);
 const [mappedAccount,setMappedAccount]=useState<string|null>(null),[mappingError,setMappingError]=useState("");
 const intent=useRef(0),alive=useRef(true),latestRevision=useRef(revision);latestRevision.current=revision;
 useEffect(()=>{alive.current=true;return()=>{alive.current=false;intent.current++}},[]);
 useEffect(()=>{intent.current++;setResult(null)},[revision]);
 const row=rows.find(item=>item.line===line);
 useEffect(()=>{
  const source=file.activity_source_account,currency=row?.currency;
  setMappedAccount(null);setMappingError("");
  if(!source||!currency)return;
  let current=true;
  void request({action:"activity_cash_mapping",source_account:source,currency}).then(response=>{
   if(!current)return;
   const mapping=(response as LedgerResponse&{activity_cash_mapping?:{source_account:string;currency:string;account:string|null}}).activity_cash_mapping;
   if(!mapping||mapping.source_account!==source||mapping.currency!==currency){setMappingError("来源账户归属回执不匹配，仍须本人核对账户。");return}
   if(mapping.account&&!accounts.some(item=>item.id===mapping.account&&item.currency===currency)){setMappingError("已确认的来源账户归属不在当前同币种账户中，请核对账本。");return}
   setMappedAccount(mapping.account);if(mapping.account)setAccount(selected=>selected||mapping.account!);
  }).catch(()=>{if(current)setMappingError("暂未读到已确认的来源账户归属；可手动选择，提交时仍由账本核验。")});
  return()=>{current=false};
 },[file.id,file.raw_sha256,file.activity_source_account,row?.currency,revision]);
 const selected=accounts.find(item=>item.id===account);
 const requestedOffset=offset===""?null:Number(offset);
 const requestedCutoff=requestedOffset===null?null:sourceCutoffMillis(cutoff,requestedOffset);
 function changed(){intent.current++;setResult(null);setError("");}
 async function compare(){
  if(!row||!selected||selected.currency!==row.currency||requestedCutoff===null||requestedOffset===null||!evidence.trim()||!confirmed||busy)return;
  const currentIntent=++intent.current,sourceLine=row.line,accountId=selected.id,cutoffMs=requestedCutoff,offsetMinutes=requestedOffset,ledgerRevision=revision;
  setBusy(true);setError("");setResult(null);
  try{
   const response=await request({action:"activity_cash_compare",file_id:file.id,source_line:sourceLine,account:accountId,cutoff_ms:cutoffMs,offset_minutes:offsetMinutes,mapping_evidence:evidence.trim()}) as LedgerResponse&{activity_cash_comparison?:Comparison|null};
   if(!alive.current||currentIntent!==intent.current||latestRevision.current!==ledgerRevision)return;
   const compared=response.activity_cash_comparison;
   if(!compared||compared.file_id!==file.id||compared.raw_sha256!==file.raw_sha256||compared.source_line!==sourceLine||compared.account!==accountId||compared.currency!==row.currency||compared.cutoff_ms!==cutoffMs||compared.offset_minutes!==offsetMinutes||compared.mapping_evidence!==evidence.trim()||!compared.source_account){
    setError("现金比较回执与当前来源、账户或截止时点不匹配，未显示结果。");return;
   }
   setResult(compared);
  }catch(caught){if(alive.current&&currentIntent===intent.current)setError(String(caught));}
  finally{if(alive.current)setBusy(false);}
 }
 return <section aria-label="活动报表现金只读比较" className="ledger-receipt activity-cash-workspace workspace-form-layout">
  <h4>原币已结算现金 · 与本地账本只读比较</h4><details className="activity-cash-help"><summary>比较范围与时间口径</summary>
  <p className="hint">报表只声明期间结束日期，不提供可直接确信的精确 UTC 截止时刻。请核对原文账户归属及实际截止，明确来源当地时间与 UTC 偏移。结果只表示所选条件下的数值比较，不证明券商真实性、交易完整或正式现金入账；不保存为已确认文件现金报告。</p></details>
  <WorkspaceFormSection title="来源与时点">
   <label>报表原币来源行<select aria-label="报表现金来源行" value={line} disabled={busy} onChange={event=>{changed();setLine(Number(event.target.value));setAccount("");setConfirmed(false)}}><option value={0}>请选择</option>{rows.map(item=><option value={item.line} key={item.line}>{item.currency} · 原文行 {item.line}</option>)}</select></label>
   <label>对应本地账户<select aria-label="活动报表现金对账账户" value={account} disabled={busy||!row} onChange={event=>{changed();setAccount(event.target.value);setConfirmed(false)}}><option value="">请选择</option>{accounts.filter(item=>item.currency===row?.currency).map(item=><option value={item.id} key={item.id}>{item.label} · {item.currency}</option>)}</select></label>
   {mappedAccount&&<p role="status">该券商来源账户 {file.activity_source_account} · {row?.currency} 已由成交或现金确认归属本地账户 {accounts.find(item=>item.id===mappedAccount)?.label??mappedAccount}。核对将沿用此归属；改选其他账户会被账本拒绝。</p>}
   {mappingError&&<p role="alert">{mappingError}</p>}
   <label>来源当地截止时点<WorkspaceDateTimeField aria-label="活动报表现金当地截止时点" type="datetime-local" step="1" value={cutoff} disabled={busy} onChange={event=>{changed();setCutoff(event.target.value);setConfirmed(false)}}/></label>
   <label>来源 UTC 偏移（分钟）<input aria-label="活动报表现金 UTC 偏移" type="number" min="-840" max="840" value={offset} disabled={busy} onChange={event=>{changed();setOffset(event.target.value);setConfirmed(false)}}/></label>
   <label>账户映射及截止依据<input aria-label="活动报表现金核对依据" value={evidence} maxLength={2048} disabled={busy} onChange={event=>{changed();setEvidence(event.target.value);setConfirmed(false)}}/></label>
  </WorkspaceFormSection>
  {row&&<details className="activity-cash-source"><summary>原文来源与金额</summary>{row&&<p className="hint">原文行 {row.line} · {row.currency} 已结算现金总数 {row.total}，证券 {row.securities}，期货 {row.futures}。原文 SHA-256 {file.raw_sha256}</p>}</details>}
  <label className="review-check"><input type="checkbox" checked={confirmed} disabled={busy} onChange={event=>{changed();setConfirmed(event.target.checked)}}/>已核对报表来源账户、本地账户及来源当地截止时点的依据</label>
  <WorkspaceFormActions><button type="button" disabled={busy||!row||!selected||requestedCutoff===null||!evidence.trim()||!confirmed} onClick={()=>void compare()}>只读比较原币现金</button></WorkspaceFormActions>
  {result&&<WorkspaceRecordFields rows={[["本地现金",`${result.status.derived??"未知"} ${result.currency}`],["来源现金",`${result.source_total} ${result.currency}`],["差额",result.status.difference??"未提供"],["比较结果",result.status.status==="matched"?"所选条件下数值一致（不证明完整）":result.status.status==="difference"?"所选条件下存在数值差异":"当前条件下无法确定"]]}/>}{result&&<details className="activity-cash-comparison-source"><summary>比较来源与有效范围</summary>{result&&<p role="status">{result.status.status==="matched"?"所选条件下数值一致（不证明完整）":result.status.status==="difference"?"所选条件下存在数值差异":"当前条件下无法确定"} · 本地 {result.status.derived??"未知"} / 来源 {result.source_total} {result.currency}{result.status.difference?` · 差额 ${result.status.difference}`:""} · 来源账户 {result.source_account} · 原文行 {result.source_line} · 截止 {new Date(result.cutoff_ms).toISOString()}。本结果只在当前输入与账本状态下有效，重开须重新核对。</p>}</details>}
  {error&&<p role="alert">{error}</p>}
 </section>;
}
