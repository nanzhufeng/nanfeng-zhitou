import { useEffect, useRef, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import type { MarketInsight } from './MarketInsightPanel';
import type { AiView } from './AiPanel';
import { marketInsightStatusNames } from './marketInsightStatusNames';
import { aiTaskStateNames } from './aiTaskStateNames';
type Request = (operation: Record<string, unknown>) => Promise<LedgerResponse>;
function useRead<T>(action: string, owner: string, request: Request, select: (response: LedgerResponse) => T) {
  const bridge = useRef(request); bridge.current = request;
  const [value, setValue] = useState<T | null>(null), [error, setError] = useState(false), [revision, setRevision] = useState(0);
  useEffect(() => {
    let disposed = false;
    setValue(null); setError(false);
    void bridge.current({ action }).then(response => { const result = select(response); if (!disposed) setValue(result); }).catch(() => { if (!disposed) setError(true); });
    return () => { disposed = true; };
  }, [action, owner, revision]);
  return { value, error, refresh: () => setRevision(r => r + 1) };
}
export function HomeMarketSignals({ owner, request }: { owner: string; request: Request }) {
  const state = useRead<MarketInsight[]>('market_insight_list', owner, request, response => {
    const items = response.market_insights;
    if (!Array.isArray(items) || items.some(item => item.owner !== owner || !item.draft || !marketInsightStatusNames[item.status])) throw Error('市场线索回执无效');
    return [...items].sort((a, b) => b.recorded_ms - a.recorded_ms);
  });
  return <div aria-label="首页真实市场线索">
    <h3>已归档市场线索</h3>
    {state.error ? <p role="alert">市场线索读取失败，未推断没有变化。</p> : state.value ? state.value.length ? state.value.slice(0, 3).map(item => <article key={item.draft.id}><strong>{item.draft.title}</strong><p>{marketInsightStatusNames[item.status]} · 人工线索，非市场风险结论</p><p>来源：{item.draft.source_url} · 观察时点 {new Date(item.draft.observed_ms).toLocaleString()}</p></article>) : <p>当前身份没有已归档市场线索；行情与市场风险仍待核验。</p> : <p role="status">正在读取当前身份市场线索…</p>}
    {state.error && <button type="button" onClick={state.refresh}>重读市场线索</button>}
  </div>;
}
export function HomeAiSignals({ owner, request }: { owner: string; request: Request }) {
  const state = useRead<AiView>('ai_view', owner, request, response => {
    const view = response.ai_view;
    if (!view || !Array.isArray(view.tasks) || view.tasks.some(t => t.task?.scope?.owner !== owner || !t.task?.id || !aiTaskStateNames[t.state])) throw Error('AI任务回执无效');
    return view;
  });
  return <div aria-label="首页真实AI任务">
    {state.error ? <p role="alert">AI任务读取失败，请到研究页核对。</p> : state.value ? state.value.tasks.length ? <><p>以下为已记录任务状态；候选不等于正式判断。</p>{state.value.tasks.slice(0, 3).map(t => <article key={t.task.id}><strong>{t.task.purpose}</strong><p>{aiTaskStateNames[t.state]} · {t.task.privacy?.local_only ? '本地合成' : '外部服务任务'}</p><small>任务 {t.task.id}</small></article>)}</> : <p>当前身份尚无已记录AI任务；人工研究不受影响。</p> : <p role="status">正在读取当前身份AI任务…</p>}
    {state.error && <button type="button" onClick={state.refresh}>重读AI任务</button>}
  </div>;
}
