import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Evidence = { fileName: string; mediaType: string; encoding: string; sha256: string; bytes: number; text: string; records: number; minColumns: number; maxColumns: number; validator: string };
type Candidate = { candidateId: string; evidence: Evidence };
type Stored = { document: Candidate & { reviewedText: string }; confirmedAt: string };

export function FileProbe() {
  const [busy, setBusy] = useState(false);
  const [candidate, setCandidate] = useState<Candidate | null>(null);
  const [stored, setStored] = useState<Stored | null>(null);
  const [review, setReview] = useState("");
  const [checked, setChecked] = useState(false);
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  const evidence = candidate?.evidence ?? stored?.document.evidence;

  async function select() {
    setBusy(true); setCandidate(null); setStored(null); setChecked(false); setError(""); setStatus("请选择本地样本，等待读取与校验…");
    try {
      const result = await invoke<({ status: "ready" } & Candidate) | { status: "cancelled" }>("select_file_probe");
      if (result.status === "cancelled") setStatus("已取消，没有保存文件样本。");
      else { setCandidate(result); setReview(result.evidence.text); setStatus("来源已校验，候选尚未保存。请核对原文并确认。"); }
    } catch (cause) { setStatus(""); setError(typeof cause === "string" ? cause : "文件读取失败，请重试。"); }
    finally { setBusy(false); }
  }
  async function confirm() {
    if (!candidate || !checked) return;
    setBusy(true); setError("");
    try {
      setStored(await invoke<Stored>("confirm_file_probe", { candidateId: candidate.candidateId, reviewedText: review }));
      setCandidate(null); setChecked(false); setStatus("已确认并加密保存原文件及审阅文字；未写入正式账本。");
    } catch (cause) { setError(typeof cause === "string" ? cause : "样本保存失败，请重试。"); }
    finally { setBusy(false); }
  }
  async function read() {
    setBusy(true); setError(""); setStatus(""); setCandidate(null); setStored(null); setChecked(false);
    try { setStored(await invoke<Stored>("read_file_probe")); setStatus("已恢复确认样本，原始字节、哈希与来源证据一致。"); }
    catch (cause) { setError(typeof cause === "string" ? cause : "读取确认样本失败。"); }
    finally { setBusy(false); }
  }
  return <section aria-labelledby="file-heading">
    <h2 id="file-heading">文件输入与审阅</h2>
    <p>仅使用本地 UTF-8 TXT / CSV 合成工程样本，最多 1 MiB。关闭程序会丢弃未确认候选。</p>
    <div className="actions">
      <button disabled={busy} onClick={select}>选择文件样本</button>
      <button disabled={busy} onClick={read}>读取已确认文件</button>
    </div>
    {status && <p role="status">{status}</p>}
    {error && <p className="error" role="alert">{error}</p>}
    {evidence && <>
      <dl><dt>原始文件</dt><dd>{evidence.fileName} · {evidence.bytes} 字节 · {evidence.encoding}</dd>
        <dt>SHA-256</dt><dd>{evidence.sha256}</dd>
        <dt>结构校验</dt><dd>{evidence.records} 条记录 · {evidence.minColumns}–{evidence.maxColumns} 列 · {evidence.validator}</dd></dl>
      <p className="hint">这里只校验文本与 CSV 结构。日期、币种、金额和交易含义尚未解析；文件文字和公式不会执行。</p>
      <details><summary>查看保留的原文</summary><pre className="ocr-text file-source">{evidence.text}</pre></details>
    </>}
    {candidate && <div className="ocr-review">
      <label htmlFor="file-review">审阅文字（修改不覆盖原文件）</label>
      <textarea id="file-review" rows={5} maxLength={1048576} value={review} disabled={busy} onChange={(e) => { setReview(e.target.value); setChecked(false); }} />
      <label className="review-check"><input type="checkbox" disabled={busy} checked={checked} onChange={(e) => setChecked(e.target.checked)} />我已核对这份合成样本，确认保存到加密工程目录。</label>
      <button disabled={busy || !checked || !review.trim()} onClick={confirm}>确认保存文件样本</button>
    </div>}
    {stored && <div><h3>已确认的审阅文字</h3><pre className="ocr-text file-source">{stored.document.reviewedText}</pre><p className="hint">确认时间：{new Date(Number(stored.confirmedAt)).toLocaleString("zh-CN")}</p></div>}
  </section>;
}
