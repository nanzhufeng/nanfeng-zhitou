import {ReminderWorkbench} from './ReminderWorkbench';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import { useEffect, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import type { DecisionView } from './TypedDecisionPanel';
import { collectDueDecisions, type DueDecision } from './decisionDue';

type Choice = 'acknowledge' | 'snooze' | 'close' | 'reopen';
type Handling = { id: string; decision_id: string; choice: Choice;
  handled_ms: number; snoozed_until_ms: number | null; reason: string };
type AlertResponse = LedgerResponse & { decision_alert_handling?: Handling[] | null };
type Draft = { until: string; reason: string };
const empty: Draft = { until: '', reason: '' };

export function DecisionDuePanel({ request, onOpenDecision, readonly = false }: {
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse>;
  onOpenDecision: (decisionId: string) => void;
  readonly?: boolean;
}) {
  const [view, setView] = useState<DecisionView | null>(null);
  const [handling, setHandling] = useState<Handling[] | null>(null);
  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [uncertain, setUncertain] = useState(false);

  async function refresh() {
    setBusy(true); setError('');
    try {
      const response = await request({ action: 'typed_decision_view' });
      if (!response.typed_decision_view) throw new Error('决定历史未返回，无法判断验证日期。');
      const status = await request({ action: 'decision_alert_view' }) as AlertResponse;
      if (!Array.isArray(status.decision_alert_handling)) throw new Error('提醒处理历史未返回，不能把决定待办当作未读。');
      setView(response.typed_decision_view);
      setHandling(status.decision_alert_handling);
      setUncertain(false);
    } catch (failure) { setView(null); setHandling(null); setError(String(failure)); }
    finally { setBusy(false); }
  }
  useEffect(() => { void refresh(); }, []);

  async function handle(item: DueDecision, choice: Choice) {
    if (uncertain) { setError('上次决定提醒处理结果未确定，请先重新读取历史核对。'); return; }
    if (readonly) { setError('恢复资料库只读，不能写入提醒处理。'); return; }
    const draft = drafts[item.id] ?? empty;
    const until = choice === 'snooze' ? new Date(draft.until).getTime() : null;
    if (choice === 'snooze' && (until === null || !Number.isFinite(until) || until <= Date.now())) {
      setError('请选择将来的延后日期和时间。'); return;
    }
    if (choice === 'close' && !draft.reason.trim()) {
      setError('关闭提醒须写明原因；原计划或决定不会因此成为已验证。'); return;
    }
    setBusy(true); setUncertain(true); setError('');
    try {
      const response = await request({ action: 'decision_alert_handle', decision_id: item.id,
        choice, snoozed_until_ms: until, reason: draft.reason.trim() }) as AlertResponse;
      if (!Array.isArray(response.decision_alert_handling)) throw new Error('提醒处理未返回确认历史。');
      await refresh();
    } catch (failure) { setUncertain(true); setError(`决定提醒处理结果尚未确定，请重新读取历史后再操作：${String(failure)}`); setBusy(false); }
  }

  const due = view ? collectDueDecisions(view.decisions, Date.now()) : [];
  const latest = new Map<string, Handling>();
  for (const entry of handling ?? []) latest.set(entry.decision_id, entry);
  const state = (item: DueDecision) => latest.get(item.id);
  const active = due.filter(item => {
    const entry = state(item);
    return entry?.choice !== 'close' && !(entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > Date.now());
  });
  const deferred = due.filter(item => state(item)?.choice === 'snooze' && (state(item)?.snoozed_until_ms ?? 0) > Date.now());
  const closed = due.filter(item => state(item)?.choice === 'close');
  function updateDraft(id: string, field: keyof Draft, value: string) {
    setDrafts(previous => ({ ...previous, [id]: { ...(previous[id] ?? empty), [field]: value } }));
  }
  function rows(items: DueDecision[]) { return <ul>{items.map(item => {
    const entry = state(item);
    const draft = drafts[item.id] ?? empty;
    return <li key={item.id} className="reminder-card"><div className="reminder-card-summary">
      <strong>{item.title}</strong> · {item.stage === 'plan' ? '计划待核' : '决定待验证'} · 第 {item.version} 版 · 原定 {new Date(item.dueMs).toLocaleDateString('zh-CN')}
      <span> · {uncertain ? '处理待核对' : entry?.choice === 'close' ? '已关闭提醒' : entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > Date.now()
        ? `已延后至 ${new Date(entry.snoozed_until_ms!).toLocaleString('zh-CN')}` : entry?.choice === 'acknowledge' ? '已确认' : '未读'}</span>
      </div><WorkspaceFormActions>
      <button type="button" aria-label={`打开决定版本 ${item.id}`} onClick={() => onOpenDecision(item.id)}>打开原{item.stage === 'plan' ? '计划' : '决定'}</button>
      {entry?.choice === 'close' ? <button type="button" disabled={busy || readonly || uncertain} aria-label={`恢复决定提醒 ${item.id}`}
        onClick={() => void handle(item, 'reopen')}>恢复提醒</button> : <>
        {entry?.choice !== 'acknowledge' && <button type="button" disabled={busy || readonly || uncertain} aria-label={`确认决定提醒 ${item.id}`}
          onClick={() => void handle(item, 'acknowledge')}>确认已读</button>}
      </>}
      </WorkspaceFormActions>
      {entry?.choice!=='close'&&<details className="reminder-options" aria-label={`提醒处理选项 ${item.id}`}><WorkspaceDisclosureSummary>延后或关闭</WorkspaceDisclosureSummary>
        <label>延后至 <WorkspaceDateTimeField type="datetime-local" aria-label={`决定延后日期 ${item.id}`} disabled={busy || readonly || uncertain} value={draft.until}
          onChange={event => updateDraft(item.id, 'until', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.until} aria-label={`延后决定提醒 ${item.id}`}
          onClick={() => void handle(item, 'snooze')}>延后</button></WorkspaceFormActions>
        <label>关闭原因 <input aria-label={`决定关闭原因 ${item.id}`} disabled={busy || readonly || uncertain} value={draft.reason}
          onChange={event => updateDraft(item.id, 'reason', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.reason.trim()} aria-label={`关闭决定提醒 ${item.id}`}
          onClick={() => void handle(item, 'close')}>关闭提醒</button></WorkspaceFormActions>
      </details>}
    </li>;
  })}</ul>; }
  return <ReminderWorkbench title="计划与决定验证日期" label="决定到期验证" description="只读取当前身份最新版本的计划或决定。到期计划仍可能未执行；打开原版本后可由本人核对来源并发起复盘。确认、延后或关闭提醒不等于执行或完成验证，不会修改冻结版本。本人可在设置另行授权本次会话的通用系统通知。" refreshLabel="重新读取计划与决定验证日期" busy={busy} error={error} onRefresh={()=>void refresh()}>
    {view && handling && <>
      {active.length ? rows(active) : <p>当前没有需要立即处理的计划或决定验证提醒。</p>}
      {deferred.length > 0 && <details><summary>已延后（{deferred.length}）</summary>{rows(deferred)}</details>}
      {closed.length > 0 && <details><summary>已关闭提醒（{closed.length}）</summary>{rows(closed)}</details>}
    </>}
  </ReminderWorkbench>;
}
