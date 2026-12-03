import {useEffect,useRef,useState} from "react";
import type {LedgerResponse} from "./Ledger";
import type {FileSummary,FileReceipt,CashCheck} from "./FileFlow";
import {hasExplicitFileReceiptState} from "./FileFlow";
import {WorkspaceFormSection} from "./WorkspaceFormSection";
import {WorkspaceFormActions} from "./WorkspaceFormActions";
import {WorkspaceRecordFields} from "./WorkspaceRecordFields";
import './source-history-layout.css';

export function SourceHistory({request}:{request:(r:Record<string,unknown>)=>Promise<LedgerResponse>}){
  const epoch=useRef(0);
  useEffect(()=>()=>{epoch.current++},[]);
  const [receiptState,setReceiptState]=useState<"idle"|"loading"|"loaded"|"error">("idle");
  const [files,setFiles]=useState<FileSummary[]>([]),[selected,setSelected]=useState<FileSummary|null>(null);
  const [receipt,setReceipt]=useState<FileReceipt|null>(null),[cash,setCash]=useState<CashCheck[]>([]);
  const [busy,setBusy]=useState(false),[error,setError]=useState("");
  const [sourcesLoaded,setSourcesLoaded]=useState(false),[cashLoaded,setCashLoaded]=useState(false);
  async function call(r:Record<string,unknown>,validate?:(response:LedgerResponse)=>void){if(busy)return;setBusy(true);setError("");try{const response=await request(r);validate?.(response);return response}catch(e){setError(String(e))}finally{setBusy(false)}}
  return <section className="source-history-workspace workspace-form-layout" aria-label="来源、导入回执与现金核对记录">
    <section className="source-history-files" aria-label="来源与导入回执">
      <h2>来源与导入回执</h2>
      <WorkspaceFormSection title="选择归档来源">
        <label>只读来源文件<select aria-label="只读来源文件" disabled={busy} value={selected?.id??""} onChange={async e=>{
          const serial=++epoch.current,f=files.find(f=>f.id===e.target.value)??null;
          setSelected(f);setReceipt(null);setReceiptState(f?"loading":"idle");
          if(f){const r=await call({action:"file_receipt",file_id:f.id},response=>{if(!hasExplicitFileReceiptState(response)||(response.file_receipt&&response.file_receipt.file_id!==f.id))throw new Error("确认回执缺失或与来源不一致，请重新读取。");});if(serial!==epoch.current)return;
            if(!r){setReceiptState("error");return;}
            setReceipt(r.file_receipt);setReceiptState("loaded");}
        }}><option value="">请选择</option>{files.map(f=><option key={f.id} value={f.id}>{f.name} · {f.raw_sha256.slice(0,8)}</option>)}</select></label>
      </WorkspaceFormSection>
      <WorkspaceFormActions><button disabled={busy} onClick={async()=>{const r=await call({action:"file_sources",offset:files.length},response=>{const page=response.file_page;if(!Array.isArray(page)||page.length>20||page.some(file=>!file.id||files.some(existing=>existing.id===file.id))||new Set(page.map(file=>file.id)).size!==page.length)throw new Error("来源分页回执与当前目录不一致，请重新核对来源。");});if(r?.file_page){setFiles([...files,...r.file_page]);setSourcesLoaded(true)}}}>读取下一页来源文件</button></WorkspaceFormActions>
      <div className="source-history-status" role="status" aria-live="polite">{selected?(receiptState==="loaded"?(receipt?`已确认导入回执：${receipt.commits.reduce((n,c)=>n+c.imported.length,0)} 条交易，${receipt.commits.reduce((n,c)=>n+c.skipped.length,0)} 行跳过`:"此来源尚无整文件确认回执。"):receiptState==="error"?"回执读取失败，尚不能判断是否已确认。":"正在读取该来源回执…"):(sourcesLoaded?(files.length?`已读取 ${files.length} 个来源，请选择查看回执。`:"暂无已归档来源。"):"读取已归档来源后，选择文件查看导入回执。")}</div>
      {selected&&<article className="source-history-record" aria-label="已选择的来源记录">
        <h3>{selected.name}</h3>
        <details><summary>来源信息与原始字段</summary>
          <WorkspaceRecordFields rows={[["解析格式",selected.parser],["原文 SHA-256",selected.raw_sha256]]}/>
          <div className="source-history-groups">{selected.groups.map(g=><WorkspaceRecordFields key={g.id} rows={[["来源账户",g.source_account],["证券",g.symbol],["市场",g.venue],["币种",g.currency],["来源行",g.lines.join("、")]]}/>)}</div>
          <details><summary>查看原始字段解析</summary><pre>{JSON.stringify(selected.document,null,2)}</pre></details>
        </details>
        {receiptState==="loaded"&&receipt&&<details><summary>查看冻结确认与逐行决定</summary><pre>{JSON.stringify(receipt,null,2)}</pre></details>}
      </article>}
    </section>
    <section className="source-history-cash" aria-label="历史现金核对">
      <h2>历史现金核对</h2>
      <WorkspaceFormActions><button disabled={busy} onClick={async()=>{const r=await call({action:"cash_reports"},response=>{if(!Array.isArray(response.cash_reports)||response.cash_reports.some(row=>!row||!row.status||typeof row.status.status!=="string"))throw new Error("历史现金核对回执缺失或不完整，请重新读取。");});if(r){setCash(r.cash_reports);setCashLoaded(true)}}}>读取历史现金对账</button></WorkspaceFormActions>
      <div className="source-history-status" role="status">{cashLoaded?(cash.length?`已读取 ${cash.length} 条历史现金核对记录。`:"暂无历史现金核对记录。"):"读取历史记录后查看当时核对结果。"}</div>
      <div className="source-history-cash-records">{cash.map((c,n)=><article className="source-history-record" key={n}>
        <h3>{c.currency} · {c.status.status==="matched"?"数值相符":c.status.status==="difference"?"存在差额":"结果未知"}</h3>
        <WorkspaceRecordFields rows={[["本地现金",c.status.derived??"未知"],["来源现金",c.status.stated??"未提供"],["差额",c.status.difference??"—"],["核对时点",new Date(c.cutoff_ms).toLocaleString()]]}/>
        {c.status.reason&&<p>{c.status.reason}</p>}
        <details><summary>核对来源与原始记录</summary><p>{c.source}</p><WorkspaceRecordFields rows={[["原文 SHA-256",c.raw_sha256],["原始状态",c.status.status],["来源文件",c.file_id],["账户",c.account]]}/></details>
      </article>)}</div>
    </section>
    {error&&<p role="alert">{error.replace(/^Error:\s*/,"")}</p>}
  </section>;
}
