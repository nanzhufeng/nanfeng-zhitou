import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Evidence = {
  source: "image" | "camera"; mimeType: string; sha256: string; bytes: number;
  originalWidth: number; originalHeight: number; width: number; height: number;
  exifOrientation: number; engine: string; text: string;
  lines: { text: string; bounds: [number, number, number, number] | null; confidence: number | null }[];
};
type Candidate = { candidateId: string; evidence: Evidence };
type StoredReview = { document: Candidate & { reviewedText: string }; confirmedAt: string };

export function OcrProbe() {
  const [busy, setBusy] = useState(false);
  const [candidate, setCandidate] = useState<Candidate | null>(null);
  const [reviewedText, setReviewedText] = useState("");
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  const [stored, setStored] = useState<StoredReview | null>(null);
  const [checked, setChecked] = useState(false);

  async function capture(source: "image" | "camera") {
    setBusy(true); setCandidate(null); setStored(null); setChecked(false); setError(""); setStatus("等待图片输入、本机识别与系统安全验证…");
    try {
      const result = await invoke<{ status: string; candidateId: string | null; evidence: Evidence | null }>("capture_ocr_probe", { source });
      if (result.status === "ready" && result.candidateId && result.evidence) {
        setCandidate({ candidateId: result.candidateId, evidence: result.evidence });
        setReviewedText(result.evidence.text); setStatus("候选已生成，尚未保存。请逐项核对识别内容。");
      } else {
        const messages: Record<string, string> = {
          cancelled: "已取消，没有保存样本。", unavailable: "当前环境没有可用的图片或相机应用。",
          permission_denied: "所选图片的读取权限不可用，请重新选择。", invalid_image: "图片损坏或格式不支持，请选择 PNG、JPEG 或 WebP。",
          too_large: "图片或识别结果超过工程限制，请裁切后重试。", no_text: "未识别到文字，请换一张清晰图片。",
          timed_out: "识别超时。若任务仍占用，请等待结束或重启应用后重试。",
          recognition_failed: "本机识别未完成，请换图重试。", failed: "图片输入未完成，请重试。",
        };
        setStatus(messages[result.status] ?? "图片输入未完成。");
      }
    } catch (cause) { setError(typeof cause === "string" ? cause : "图片识别失败。"); setStatus(""); }
    finally { setBusy(false); }
  }

  async function confirm() {
    if (!candidate || !checked) return;
    setBusy(true); setError("");
    try {
      const result = await invoke<StoredReview>("confirm_ocr_probe", { candidateId: candidate.candidateId, reviewedText });
      setStored(result); setCandidate(null); setStatus("已确认并保存到加密工程样本；未写入正式账本。");
    } catch (cause) { setError(typeof cause === "string" ? cause : "确认未完成，请重试。"); }
    finally { setBusy(false); }
  }

  async function readStored() {
    setBusy(true); setStored(null); setCandidate(null); setChecked(false); setError(""); setStatus("");
    try { setStored(await invoke<StoredReview>("read_ocr_probe")); setStatus("已从加密资料库恢复最近的确认样本，原图哈希校验通过。"); }
    catch (cause) { setError(typeof cause === "string" ? cause : "读取失败。"); }
    finally { setBusy(false); }
  }

  const evidence = candidate?.evidence ?? stored?.document.evidence;
  return <section aria-labelledby="ocr-heading">
    <h2 id="ocr-heading">图片与 OCR 工程验证</h2>
    <p>使用合成图片验证。选图后须完成系统安全验证才显示识别候选，确认后才把原图和审阅内容存入加密工程目录。后台或切换身份后须重新选择；未确认内容在退出后丢失。</p>
    <p className="hint">支持 PNG/JPEG/WebP，原图不超过 10 MB、4800 万像素，识别图不超过 400 万像素。ML Kit 不上传图片及识别内容，SDK 会处理性能/使用指标。</p>
    <div className="actions">
      <button disabled={busy} onClick={() => capture("image")}>选择图片识别</button>
      <button disabled={busy} onClick={() => capture("camera")}>拍照识别</button>
      <button disabled={busy} onClick={readStored}>读取确认样本</button>
    </div>
    {status && <p role="status">{status}</p>}
    {error && <p className="error" role="alert">{error}</p>}
    {evidence && <>
      <dl><dt>来源</dt><dd>{evidence.source === "camera" ? "相机" : "系统选图"} · {evidence.mimeType} · {evidence.originalWidth} × {evidence.originalHeight}</dd>
        <dt>原图 SHA-256</dt><dd>{evidence.sha256}</dd>
        <dt>识别坐标口径</dt><dd>方向校正后的 {evidence.width} × {evidence.height} 像素图；保留 EXIF 方向 {evidence.exifOrientation}</dd>
        <dt>识别引擎</dt><dd>{evidence.engine}</dd></dl>
      <details><summary>查看原识别文本、坐标与引擎分数</summary>
        <pre className="ocr-text">{evidence.text}</pre>
        <p className="hint">分数由引擎提供，缺失时显示未知；不代表金额或投资判断的正确率。</p>
        <ol className="ocr-lines">{evidence.lines.map((line, i) => <li key={i}>{line.text}<small>区域：{line.bounds?.join(", ") ?? "未知"} · 分数：{line.confidence === null ? "未知" : line.confidence.toFixed(3)}</small></li>)}</ol>
      </details>
    </>}
    {candidate && <div className="ocr-review">
      <label htmlFor="ocr-reviewed">核对并修正内容</label>
      <textarea id="ocr-reviewed" rows={8} maxLength={50000} value={reviewedText} disabled={busy} onChange={(event) => { setReviewedText(event.target.value); setChecked(false); }} />
      <label className="review-check"><input type="checkbox" checked={checked} disabled={busy} onChange={(event) => setChecked(event.target.checked)} />我已核对本次工程样本的文字与数字</label>
      <button disabled={busy || !checked || !reviewedText.trim()} onClick={confirm}>确认并保存工程样本</button>
    </div>}
    {stored && <div><h3>已保存的人工确认版本</h3><pre className="ocr-text">{stored.document.reviewedText}</pre><p className="hint">确认时间：{new Date(Number(stored.confirmedAt)).toLocaleString()}</p></div>}
  </section>;
}
