import { useRef, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import type { ReviewFrozen } from './InvestmentReviewPanel';
import type { TypedDecision } from './TypedDecisionPanel';

export function DecisionReviewBacklinks({ decisions, request, onOpenReview }: {
  decisions: TypedDecision[];
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse | null>;
  onOpenReview: (reviewId: string) => void;
}) {
  const [decisionId, setDecisionId] = useState(decisions[0]?.id ?? '');
  const [history, setHistory] = useState<ReviewFrozen[] | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const sequence = useRef(0);
  const latest = new Map<string, number>();
  for (const review of history ?? []) latest.set(review.root, Math.max(latest.get(review.root) ?? 0, review.version));
  const matches = (history ?? []).filter(review => review.draft.decision_ids?.includes(decisionId));
  async function read() {
    const seq = ++sequence.current;
    setBusy(true); setError(''); setHistory(null);
    try {
      const result = await request({ action: 'investment_review_view' });
      if (!result?.investment_review_view) throw new Error('复盘历史未返回，不能推定没有引用。');
      if (seq === sequence.current) setHistory(result.investment_review_view.history);
    } catch (failure) { if (seq === sequence.current) setError(String(failure)); }
    finally { if (seq === sequence.current) setBusy(false); }
  }
  return <section aria-label="决定关联复盘" className="workspace-panel">
    <h3>决定与复盘关联</h3>
    <p>按精确决定版本查询当前身份已保存的复盘；历史版本保留，不用最新复盘替换旧引用。</p>
    <label>选择决定版本<select aria-label="查询复盘的决定版本" value={decisionId} onChange={event => {
      sequence.current++; setDecisionId(event.target.value); setHistory(null); setError(''); setBusy(false);
    }}>{decisions.map(decision => <option key={decision.id} value={decision.id}>{decision.draft.body.title} · 第 {decision.version} 版 · {decision.id}</option>)}</select></label>
    <button type="button" disabled={!decisionId || busy} onClick={() => void read()}>{busy ? '正在读取…' : '读取引用本决定的复盘'}</button>
    {error && <p role="alert">{error}</p>}
    {history && (matches.length ? <ul>{matches.map(review => <li key={review.id}>
      {review.draft.body.title} · 第 {review.version} 版 · {review.version === latest.get(review.root) ? '当前版本' : '历史版本'}
      <button type="button" aria-label={`打开复盘版本 ${review.id}`} onClick={() => onOpenReview(review.id)}>打开精确复盘版本</button>
    </li>)}</ul> : <p>当前可读复盘历史未引用此精确决定版本。</p>)}
  </section>;
}
