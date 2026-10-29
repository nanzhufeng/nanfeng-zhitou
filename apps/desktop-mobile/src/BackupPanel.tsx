import { useState } from "react";
import type { BackupInfo } from "./FileFlow";
import type { LedgerResponse } from "./Ledger";
import { invoke } from '@tauri-apps/api/core';
import { isAndroidFinancialFiles } from './NativeCsvSelection';

type ExportRequest={action:'export';backup_id:string;materials_saved:true}|{action:'status'};
type ExportReceipt={status:string;backupId?:string;fileName?:string;bytes?:number;sha256?:string};
type BackupPackage={id:string;package_path:string;bytes:number;sha256:string};

export function BackupPanel({ request,androidFiles=isAndroidFinancialFiles(),fileRequest=operation=>invoke<ExportReceipt>('financial_backup_file',{request:operation}) }: {
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse>;
  androidFiles?:boolean;fileRequest?:(operation:ExportRequest)=>Promise<ExportReceipt>;
}) {
  const [backup, setBackup] = useState<BackupInfo | null>(null);
  const [recoveryCode, setRecoveryCode] = useState("");
  const [materialHandles, setMaterialHandles] = useState<BackupInfo[]>([]);
  const [materialsChecked, setMaterialsChecked] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [materialsSaved,setMaterialsSaved]=useState(false);
  const [exportReceipt,setExportReceipt]=useState<ExportReceipt|null>(null);
  const [uncertainExport,setUncertainExport]=useState<string|null>(null);
  const [packages,setPackages]=useState<BackupPackage[]|null>(null);
  const [storedAcknowledgement,setStoredAcknowledgement]=useState<string|null>(null);
  const [receiptChecked,setReceiptChecked]=useState(false);
  async function findPackages() {
    if(busy)return;setBusy(true);setError('');
    try{const result=await request({action:'backup_packages'}) as LedgerResponse&{backup_packages?:BackupPackage[]};if(!result.backup_packages)throw Error('加密包目录未返回。');setPackages(result.backup_packages);}
    catch(cause){setError(cause instanceof Error?cause.message:String(cause));}finally{setBusy(false);}
  }
  async function exportFile(status=false,selectedId=backup?.id,acknowledged=Boolean(recoveryCode&&materialsSaved)) {
    if(busy||!status&&(!selectedId||!acknowledged||uncertainExport||!receiptChecked))return;
    setBusy(true);setError('');setExportReceipt(null);
    try{const receipt=await fileRequest(status?{action:'status'}:{action:'export',backup_id:selectedId!,materials_saved:true});setExportReceipt(receipt);if(status)setReceiptChecked(true);
      if(['pending','unknown'].includes(receipt.status))setUncertainExport(receipt.backupId??selectedId??uncertainExport);
      else if(['completed','cancelled','failed'].includes(receipt.status)&&(!uncertainExport||receipt.backupId===uncertainExport))setUncertainExport(null);
      // Empty or an unrelated receipt never proves an uncertain attempt did not copy.
    }
    catch{if(status)setReceiptChecked(false);if(!status&&selectedId)setUncertainExport(selectedId);setError('导出结果尚未确认。返回前台并重新验证同一身份后，先读取备份导出回执；请勿直接重复导出。');}
    finally{setBusy(false);}
  }

  async function create() {
    setBusy(true); setError(""); setBackup(null); setRecoveryCode(""); setMaterialHandles([]); setMaterialsChecked(false);setMaterialsSaved(false);setExportReceipt(null);
    try {
      const result = await request({ action: "backup" });
      if (!result.backup) throw new Error("备份操作没有返回加密包，请核对账本回执。");
      setBackup(result.backup);
      const material = await request({ action: "reveal_recovery", backup_id: result.backup.id });
      if (!material.recovery_code) throw new Error("加密包已生成，但尚未取得恢复材料；请在锁定或关闭软件前重试取出，否则该备份无法恢复。");
      setRecoveryCode(material.recovery_code);
    } catch (cause) { setError(cause instanceof Error?cause.message:String(cause)); }
    finally { setBusy(false); }
  }
  async function reveal(candidate = backup) {
    if (!candidate) return;
    setBusy(true); setError(""); setRecoveryCode("");setMaterialsSaved(false);
    try {
      const result = await request({ action: "reveal_recovery", backup_id: candidate.id });
      if (!result.recovery_code) throw new Error("未取得恢复材料，请核对备份状态。");
      setBackup(candidate);
      setRecoveryCode(result.recovery_code);
    } catch (cause) { setError(cause instanceof Error?cause.message:String(cause)); }
    finally { setBusy(false); }
  }
  async function findMaterials() {
    setBusy(true); setError(""); setMaterialHandles([]); setMaterialsChecked(false);
    try {
      const result = await request({ action: "backup_materials" }) as LedgerResponse & { backup_materials?: BackupInfo[] };
      if (!result.backup_materials) throw new Error("未取得当前解锁期间的备份目录，请稍后重试。");
      setMaterialHandles(result.backup_materials);
      setMaterialsChecked(true);
    } catch (cause) { setError(cause instanceof Error?cause.message:String(cause)); }
    finally { setBusy(false); }
  }
  return <section className="settings-card" aria-label="当前身份加密备份">
    <h2>当前身份的加密备份</h2>
    <p>创建当前金融资料库的加密快照，包含库内账务、原始来源、历史和冻结记录。独立公开资料、身份偏好、AI服务设置与凭据不在此包内。备份包与恢复材料必须分开保管；本机副本不能防止磁盘损坏。</p>
    <button type="button" disabled={busy||Boolean(uncertainExport)} onClick={() => void create()}>创建加密备份</button>
    <button type="button" disabled={busy} onClick={() => void findMaterials()}>查找待取恢复材料</button>
    {androidFiles&&<button type="button" disabled={busy} onClick={()=>void exportFile(true)}>读取备份导出回执</button>}
    {androidFiles&&<><button type="button" disabled={busy} onClick={()=>void findPackages()}>列出已有金融备份包</button>{packages&&(packages.length?packages.map(item=><div key={item.id} aria-label="已有金融备份包"><p className="vault-location">{item.package_path}</p><p>{item.bytes} 字节 · 文件目录不代表已解密、身份审计或恢复材料仍可取回。</p><label><input type="checkbox" checked={storedAcknowledgement===item.id} onChange={e=>setStoredAcknowledgement(e.target.checked?item.id:null)}/>我有这份包单独保管的恢复材料，并已核对已有外部文件</label><button type="button" disabled={busy||!receiptChecked||Boolean(uncertainExport)||storedAcknowledgement!==item.id} onClick={()=>void exportFile(false,item.id,true)}>保存该加密备份文件</button></div>):<p role="status">当前身份目录没有已有金融加密包。</p>)}</>}
    {materialsChecked && (materialHandles.length ? <div aria-label="待取恢复材料备份">{materialHandles.map(item => <div key={item.id}><span className="vault-location">{item.package_path}</span><button type="button" disabled={busy} onClick={() => void reveal(item)}>取出这份备份的恢复材料</button></div>)}</div> : <p role="status">当前解锁期间没有可取回材料的备份；请检查是否已锁定或关闭资料库。</p>)}
    {backup && <div><p role="status">{recoveryCode ? "已生成加密备份包及恢复材料：" : "加密包已生成，尚未取得恢复材料："}<span className="vault-location">{backup.package_path}</span></p>
      {!recoveryCode && <button type="button" disabled={busy} onClick={() => void reveal()}>重新取出恢复材料</button>}
      {recoveryCode && <label>恢复材料（隐藏，请立即复制并与备份包单独保管）<input aria-label="恢复材料" type="password" autoComplete="off" readOnly value={recoveryCode} /></label>}
      {androidFiles&&recoveryCode&&<><label><input type="checkbox" checked={materialsSaved} onChange={e=>setMaterialsSaved(e.target.checked)}/>已将恢复材料与备份包分开保管</label><button type="button" disabled={busy||!receiptChecked||!materialsSaved||Boolean(uncertainExport)} onClick={()=>void exportFile()}>保存加密备份文件</button><p className="hint">系统保存窗口会锁定私人资料。这里只复制这份已授权的加密包；返回后重新验证同一身份，再读取导出回执。恢复材料不会写入备份文件或导出回执。</p></>}
      <p className="hint">没有单独保管的恢复材料，备份包无法恢复；关闭或锁定资料库后不能重新取出本次材料。</p>
      <p className="hint">可在下方“从已有备份恢复并审阅”验证备份；恢复会创建独立只读工作区，当前库保留。</p>
    </div>}
    {exportReceipt&&<p role="status">{exportReceipt.status==='completed'?`已保存加密备份文件：${exportReceipt.fileName} · ${exportReceipt.bytes} 字节。请与单独保管的恢复材料一起在下方验证。`:exportReceipt.status==='cancelled'?'已取消保存，未复制备份文件。':exportReceipt.status==='empty'?'本次运行没有当前身份的备份导出回执。':'导出尚未确认，请读取原回执核对，不要直接重发。'}</p>}
    {uncertainExport&&<p role="status">当前有尚未确认的文件导出，已禁止再次导出。读取原回执；若进程中断仍无确定结果，请核对外部文件，不能把空回执当作未复制。</p>}
    {busy && <p role="status">正在处理加密备份…</p>}
    {error && <p role="alert">{error}</p>}
  </section>;
}
