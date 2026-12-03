import { useState } from 'react';
import { invoke, isTauri } from '@tauri-apps/api/core';

type Report = {
  platform?: 'windows' | 'android';
  schema: string; appVersion: string; gitCommit: string; sourceState?: 'clean' | 'dirty' | 'unknown'; buildEpochSeconds: string; checkedAt: number;
  identityService: 'ready' | 'offline' | 'incompatible'; bundledResources: 'present' | 'missing';
  diagnosticDirectory: 'writable' | 'unavailable'; privateDatabase: 'not_checked'; journalScope: string;
  entries: { at: number; event: string; outcome: string }[];
};
type CheckReceipt = { report: Report; directory: string };
type ExportReceipt = { fileName: string; directory: string; bytes: number };
type Bridge = { available: () => boolean; invoke: typeof invoke };
const native: Bridge = { available: isTauri, invoke };
const labels = { ready: '可达且协议匹配', offline: '不可达', incompatible: '协议不兼容', present: '齐备', missing: '缺失', writable: '可写', unavailable: '不可写' };
function safeReport(r: Report): Report {
  if (r?.schema !== 'nanfeng-local-diagnostics-v1' || !/^\d+\.\d+\.\d+$/.test(r.appVersion)
    || (r.platform !== undefined && !['windows','android'].includes(r.platform))
    || !/^(?:[a-f0-9]{40}|unavailable|unknown)?$/i.test(r.gitCommit)
    || (r.sourceState !== undefined && !['clean', 'dirty', 'unknown'].includes(r.sourceState))
    || !/^\d{10}$/.test(r.buildEpochSeconds) || !Number.isSafeInteger(r.checkedAt)
    || !['ready', 'offline', 'incompatible'].includes(r.identityService)
    || !['present', 'missing'].includes(r.bundledResources)
    || !['writable', 'unavailable'].includes(r.diagnosticDirectory)
    || r.privateDatabase !== 'not_checked' || r.journalScope !== 'current_process_bounded_code_only'
    || !Array.isArray(r.entries) || r.entries.length > 128) throw new Error('invalid_report');
  const entries = r.entries.map(e => {
    if (!Number.isSafeInteger(e.at) || !['identity_action', 'boot', 'authentication', 'session_check', 'logout', 'devices', 'preferences', 'private_sample', 'finance', 'pdf_extraction', 'health_check', 'export'].includes(e.event)
      || !['completed', 'failed'].includes(e.outcome)) throw new Error('invalid_entry');
    return { at: e.at, event: e.event, outcome: e.outcome };
  });
  return { schema: r.schema, platform: r.platform ?? 'windows', appVersion: r.appVersion, gitCommit: r.gitCommit, sourceState: r.sourceState ?? 'unknown', buildEpochSeconds: r.buildEpochSeconds,
    checkedAt: r.checkedAt, identityService: r.identityService, bundledResources: r.bundledResources,
    diagnosticDirectory: r.diagnosticDirectory, privateDatabase: r.privateDatabase, journalScope: r.journalScope, entries };
}

export function LocalDiagnosticsPanel({ bridge = native }: { bridge?: Bridge }) {
  const [check, setCheck] = useState<CheckReceipt | null>(null);
  const [receipt, setReceipt] = useState<ExportReceipt | null>(null);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState('');
  const [approved, setApproved] = useState(false);
  async function run(exporting: boolean) {
    if (busy) return;
    setBusy(true); setFeedback(''); setReceipt(null);
    try {
      if (!bridge.available()) throw new Error('native_unavailable');
      if (exporting) {
        const result = await bridge.invoke<ExportReceipt>('local_diagnostic_export');
        if (!/^nanfeng-diagnostics-[0-9a-f-]{36}\.json$/i.test(result?.fileName ?? '') || !result.directory || !Number.isInteger(result.bytes) || result.bytes <= 0) throw new Error('invalid_receipt');
        setReceipt(result); setApproved(false);
        setFeedback('诊断文件已保存；可在下方查看本地位置。');
      } else {
        setApproved(false); setCheck(null);
        const result = await bridge.invoke<CheckReceipt>('local_diagnostic_check');
        if (result?.report?.schema !== 'nanfeng-local-diagnostics-v1' || !result.directory || !Array.isArray(result.report.entries)) throw new Error('invalid_report');
        setCheck({ report: safeReport(result.report), directory: result.directory }); setFeedback('本地自检已完成，请逐项审阅。');
      }
    } catch {
      // Never display native exception text: it may contain paths, tokens or response bodies.
      setFeedback(exporting ? '诊断导出未确认成功，请检查目标目录或重新自检后重试。' : '本地自检未完成，请确认原生运行环境后重试。');
    } finally { setBusy(false); }
  }
  return <section className="workspace-form-layout" aria-label="本地健康自检与导出">
    <p>仅检查本机身份服务协议、平台身份通道或捆绑资源和诊断目录写入能力；不启动服务、不读取私人数据库、不检查云端或真实模型。</p>
    <button type="button" disabled={busy} onClick={() => void run(false)}>{busy ? '正在处理…' : '运行本地自检'}</button>
    {check && <>
      <ul>
        <li>身份服务：{labels[check.report.identityService]}</li>
        <li>{check.report.platform === 'android' ? '身份原生通道' : '身份资源'}：{labels[check.report.bundledResources]}</li>
        <li>诊断目录：{labels[check.report.diagnosticDirectory]}</li>
        <li>私人数据库：未检查；服务可达不表示身份登录或财务数据完整。</li>
      </ul>
      <p>本地目标目录：<code>{check.directory}</code></p>
      <p>导出只包含构建与平台信息、自检状态，以及当前程序已记录的最多128条白名单事件类别、完成／失败状态与时间；不代表完整操作历史。重开后日志重新开始。不含身份、账户、金额、请求或响应正文、原始错误、源文件、资料库路径或凭据；目标目录仅在此页面显示，不写入诊断文件。</p>
      <label className="diagnostic-text-field">待导出字段预览<textarea aria-label="本地诊断字段预览" readOnly rows={12} value={JSON.stringify(check.report, null, 2)} /></label>
      <label><input type="checkbox" checked={approved} disabled={busy} onChange={e => setApproved(e.target.checked)} />我已审阅字段范围和本地目标，允许重新自检并导出最新状态</label>
      <button type="button" disabled={busy || !approved || check.report.diagnosticDirectory !== 'writable'} onClick={() => void run(true)}>导出本地诊断文件</button>
    </>}
    <p role="status">{feedback}</p>
    {receipt && <p aria-label="诊断导出回执">文件：<code>{receipt.directory}/{receipt.fileName}</code>；{receipt.bytes} 字节。文件仅保存在本机，未上传。</p>}
  </section>;
}
