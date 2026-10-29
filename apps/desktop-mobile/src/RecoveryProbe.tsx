import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type ExportView = { exportId: string; backupPath: string; materialDirectory: string; materialSaved: boolean; acknowledged: boolean };
type Preview = { candidateId: string; backupId: string; sourceId: string; sourceRevision: string; createdAtMs: string; schemaVersion: string; encryptedBytes: string; targetPath: string; verified: boolean };
type Stored = { location: string; revision: string; decimalEcho: string; originalHex: string };
type View = { export: ExportView | null; preview: Preview | null; stored: Stored | null; cancelled: boolean };
type Action = "prepare" | "saveMaterial" | "acknowledge" | "selectBackup" | "verifyMaterial" | "restore" | "read";

export function RecoveryProbe() {
  const [busy, setBusy] = useState(false);
  const [view, setView] = useState<View>({ export: null, preview: null, stored: null, cancelled: false });
  const [exportChecked, setExportChecked] = useState(false);
  const [restoreChecked, setRestoreChecked] = useState(false);
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  async function run(action: Action) {
    const candidateId = ["saveMaterial", "acknowledge"].includes(action) ? view.export?.exportId : view.preview?.candidateId;
    const confirmed = action === "acknowledge" ? exportChecked : action === "restore" && restoreChecked;
    setBusy(true); setError(""); setStatus("正在处理独立恢复工程样本…"); setRestoreChecked(false);
    if (action === "prepare" || action === "saveMaterial") setExportChecked(false);
    try {
      const result = await invoke<{ view: View; error: string | null }>("recovery_probe_action", { action, candidateId: candidateId ?? null, confirmed });
      setView(result.view);
      if (result.error) { setError(result.error); setStatus(""); }
      else if (result.view.cancelled) setStatus("已取消，未恢复任何资料库。");
      else setStatus({ prepare: "已生成新的合成备份。请保存并分开保管恢复材料。", saveMaterial: "原生端已保存材料文件；界面不显示完整恢复码。请确认保管。", acknowledge: "保存的材料已回读校验，内存中的导出恢复码已清除。", selectBackup: "仅冻结并预览文件头，尚未解密。请选择相配恢复材料。", verifyMaterial: "来源、版本和完整性校验通过；尚未创建恢复目标。", restore: "已确认恢复到全新目标，精确数值和二进制样本读取通过。", read: "已重新打开最近的恢复目标并核对样本。" }[action]);
    } catch (cause) {
      setView((current) => ({ ...current, preview: null })); setStatus("");
      setError(typeof cause === "string" ? cause : "恢复操作未完成，请重新核对。");
    } finally { setBusy(false); }
  }
  const exported = view.export;
  const preview = view.preview;
  return <section aria-labelledby="recovery-heading">
    <h2 id="recovery-heading">备份与恢复工程验证</h2>
    <p>使用全新合成资料库。恢复目标独立创建，当前资料库和旧代保持原样。</p>
    <div className="actions">
      <button disabled={busy || !!exported && !exported.acknowledged} onClick={() => run("prepare")}>生成合成备份</button>
      <button disabled={busy} onClick={() => run("selectBackup")}>选择备份并预览</button>
      <button disabled={busy} onClick={() => run("read")}>重新读取恢复结果</button>
    </div>
    {status && <p role="status">{status}</p>}
    {error && <p role="alert" className="error">{error}</p>}
    {exported && <div className="ocr-review">
      <h3>导出材料与保管确认</h3>
      <dl><dt>加密备份</dt><dd className="location">{exported.backupPath}</dd>
        <dt>独立材料目录</dt><dd className="location">{exported.materialDirectory}</dd></dl>
      <p className="hint">材料文件包含可解密该备份的完整恢复码，仅通过原生文件窗口保存和读取。它是明文秘密文件，依靠当前 Windows 用户目录权限；界面不会显示内容，也不会上传。这里只演练分目录保管，正式使用还需独立安全介质。</p>
      {!exported.acknowledged ? <>
        <button disabled={busy} onClick={() => run("saveMaterial")}>保存恢复材料文件</button>
        <label className="review-check"><input type="checkbox" checked={exportChecked} disabled={busy || !exported.materialSaved} onChange={(e) => setExportChecked(e.target.checked)} />我已将材料与备份分开保存，理解材料丢失后无法按此方式恢复。</label>
        <button disabled={busy || !exportChecked || !exported.materialSaved} onClick={() => run("acknowledge")}>确认材料已保管</button>
      </> : <p>已确认保管；原生内存中的导出恢复码已清除。</p>}
    </div>}
    {preview && <div className="ocr-review">
      <h3>{preview.verified ? "已校验的恢复候选" : "文件头预览 · 未解密验证"}</h3>
      <dl><dt>备份标识</dt><dd>{preview.backupId}</dd><dt>来源资料库</dt><dd>{preview.sourceId} · 第 {preview.sourceRevision} 代</dd>
        <dt>创建时间</dt><dd>{new Date(Number(preview.createdAtMs)).toLocaleString("zh-CN")}</dd><dt>版本与大小</dt><dd>Schema {preview.schemaVersion} · 密文 {preview.encryptedBytes} 字节</dd>
        <dt>拟恢复到新目标</dt><dd className="location">{preview.targetPath}</dd></dl>
      <p className="hint">预览不启动文件，也不创建资料库。校验材料只在原生端解密隔离副本；改变选择会撤销此前的确认。</p>
      <button disabled={busy} onClick={() => run("verifyMaterial")}>选择并校验恢复材料</button>
      <label className="review-check"><input type="checkbox" checked={restoreChecked} disabled={busy || !preview.verified} onChange={(e) => setRestoreChecked(e.target.checked)} />我已核对来源与新目标，确认恢复这份合成备份。</label>
      <button disabled={busy || !preview.verified || !restoreChecked} onClick={() => run("restore")}>确认恢复到新目标</button>
    </div>}
    {view.stored && <div><h3>最近读取通过的恢复结果</h3><dl>
      <dt>实际恢复位置</dt><dd className="location">{view.stored.location}</dd><dt>新资料库代次</dt><dd>{view.stored.revision}</dd>
      <dt>精确数值</dt><dd className="number">{view.stored.decimalEcho}</dd><dt>原始二进制</dt><dd>{view.stored.originalHex}</dd>
    </dl></div>}
  </section>;
}
