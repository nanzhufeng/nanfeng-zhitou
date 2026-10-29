import { useEffect, useRef, useState } from 'react';
import type { FileSummary } from './FileFlow';
import type { LedgerResponse } from './Ledger';

type Target = { fileId: string; sourceLine: number };

export function LinkedTradeSource({ target, request }: {
  target: Target;
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse>;
}) {
  const [source, setSource] = useState<FileSummary | null>(null);
  const [error, setError] = useState('');
  const requestRef = useRef(request);
  requestRef.current = request;
  useEffect(() => {
    let current = true;
    setSource(null);
    setError('');
    void requestRef.current({ action: 'file_source', file_id: target.fileId }).then(result => {
      if (!current) return;
      if (result.file?.id !== target.fileId) throw new Error('返回的来源文件与冻结关联不一致');
      setSource(result.file);
    }).catch(cause => { if (current) setError(String(cause)); });
    return () => { current = false; };
  }, [target.fileId, target.sourceLine]);
  const row = source?.document.rows.find(value => typeof value === 'object' && value !== null &&
    'line' in value && value.line === target.sourceLine);
  return <section className="workspace-panel" aria-label="成交原始来源行">
    <h3>原始来源 · 第 {target.sourceLine} 行</h3>
    {error ? <p role="alert">原始来源读取失败：{error}</p> : !source ? <p role="status">正在读取当前身份加密库中的来源文件…</p> : <>
      <p>{source.name} · {source.parser} · 原文 SHA-256 {source.raw_sha256}</p>
      {row ? <pre aria-label="原始来源字段">{JSON.stringify(row, null, 2)}</pre> :
        <p role="alert">来源文件已读取，但原始第 {target.sourceLine} 行缺失；不能拿其他行代替。</p>}
    </>}
  </section>;
}
