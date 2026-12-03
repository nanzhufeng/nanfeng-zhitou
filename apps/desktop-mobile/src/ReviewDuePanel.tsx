import {ReminderWorkbench} from './ReminderWorkbench';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import { useEffect, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import type { ReviewView } from './InvestmentReviewPanel';
import { collectDueReviewActions, type DueReviewAction } from './reviewDue';

type Choice = 'acknowledge' | 'snooze' | 'close' | 'reopen';
type Handling = { id: string; review_id: string; action_id: string; choice: Choice;
  handled_ms: number; snoozed_until_ms: number | null; reason: string };
type AlertResponse = LedgerResponse & { review_alert_handling?: Handling[] | null };
type Draft = { until: string; reason: string };
const empty: Draft = { until: '', reason: '' };

export function ReviewDuePanel({ request, onOpenReview, readonly = false }: {
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse>;
  onOpenReview: (reviewId: string) => void;
  readonly?: boolean;
}) {
  const [view, setView] = useState<ReviewView | null>(null);
  const [handling, setHandling] = useState<Handling[] | null>(null);
  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [uncertain, setUncertain] = useState(false);

  async function refresh() {
    setBusy(true); setError('');
    try {
      const response = await request({ action: 'investment_review_view' });
      if (!response.investment_review_view) throw new Error('复盘历史未返回，无法判断到期行动。');
      const status = await request({ action: 'review_alert_view' }) as AlertResponse;
      if (!Array.isArray(status.review_alert_handling)) throw new Error('提醒处理历史未返回，不能把待办当作未读。');
      setView(response.investment_review_view);
      setHandling(status.review_alert_handling);
      setUncertain(false);
    } catch (failure) { setView(null); setHandling(null); setError(String(failure)); }
    finally { setBusy(false); }
  }
  useEffect(() => { void refresh(); }, []);

  async function handle(item: DueReviewAction, choice: Choice) {
    if (uncertain) { setError('上次复盘提醒处理结果未确定，请先重新读取历史核对。'); return; }
    if (readonly) { setError('恢复资料库只读，不能写入提醒处理。'); return; }
    const key = `${item.reviewId}:${item.actionId}`;
    const draft = drafts[key] ?? empty;
    const until = choice === 'snooze' ? new Date(draft.until).getTime() : null;
    if (choice === 'snooze' && (until === null || !Number.isFinite(until) || until <= Date.now())) {
      setError('请选择将来的延后日期和时间。'); return;
    }
    if (choice === 'close' && !draft.reason.trim()) {
      setError('关闭提醒须写明原因；原复盘行动不会因此完成。'); return;
    }
    setBusy(true); setUncertain(true); setError('');
    try {
      const response = await request({ action: 'review_alert_handle', review_id: item.reviewId,
        action_id: item.actionId, choice, snoozed_until_ms: until, reason: draft.reason.trim() }) as AlertResponse;
      if (!Array.isArray(response.review_alert_handling)) throw new Error('提醒处理未返回确认历史。');
      await refresh();
    } catch (failure) { setUncertain(true); setError(`复盘提醒处理结果尚未确定，请重新读取历史后再操作：${String(failure)}`); setBusy(false); }
  }

  const due = view ? collectDueReviewActions(view.history, Date.now()) : [];
  const latest = new Map<string, Handling>();
  for (const entry of handling ?? []) latest.set(`${entry.review_id}:${entry.action_id}`, entry);
  const state = (item: DueReviewAction) => latest.get(`${item.reviewId}:${item.actionId}`);
  const active = due.filter(item => {
    const entry = state(item);
    return entry?.choice !== 'close' && !(entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > Date.now());
  });
  const deferred = due.filter(item => state(item)?.choice === 'snooze' && (state(item)?.snoozed_until_ms ?? 0) > Date.now());
  const closed = due.filter(item => state(item)?.choice === 'close');
  function updateDraft(key: string, field: keyof Draft, value: string) {
    setDrafts(previous => ({ ...previous, [key]: { ...(previous[key] ?? empty), [field]: value } }));
  }
  function rows(items: DueReviewAction[]) { return <ul>{items.map(item => {
    const key = `${item.reviewId}:${item.actionId}`;
    const entry = state(item);
    const draft = drafts[key] ?? empty;
    return <li key={key} className="reminder-card"><div className="reminder-card-summary">
      <strong>{item.text}</strong> · 原目标 {new Date(item.dueMs).toLocaleDateString('zh-CN')} · {item.reviewTitle}
      <span> · {uncertain ? '处理待核对' : entry?.choice === 'close' ? '已关闭提醒' : entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > Date.now()
        ? `已延后至 ${new Date(entry.snoozed_until_ms!).toLocaleString('zh-CN')}` : entry?.choice === 'acknowledge' ? '已确认' : '未读'}</span>
      </div><WorkspaceFormActions>
      <button type="button" aria-label={`打开复盘 ${item.reviewId}`} onClick={() => onOpenReview(item.reviewId)}>打开原复盘</button>
      {entry?.choice === 'close' ? <button type="button" disabled={busy || readonly || uncertain} aria-label={`恢复提醒 ${key}`}
        onClick={() => void handle(item, 'reopen')}>恢复提醒</button> : <>
        {entry?.choice !== 'acknowledge' && <button type="button" disabled={busy || readonly || uncertain} aria-label={`确认提醒 ${key}`}
          onClick={() => void handle(item, 'acknowledge')}>确认已读</button>}
      </>}
      </WorkspaceFormActions>
      {entry?.choice!=='close'&&<details className="reminder-options" aria-label={`提醒处理选项 ${key}`}><WorkspaceDisclosureSummary>延后或关闭</WorkspaceDisclosureSummary>
        <label>延后至 <WorkspaceDateTimeField type="datetime-local" aria-label={`延后日期 ${key}`} disabled={busy || readonly || uncertain} value={draft.until}
          onChange={event => updateDraft(key, 'until', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.until} aria-label={`延后提醒 ${key}`}
          onClick={() => void handle(item, 'snooze')}>延后</button></WorkspaceFormActions>
        <label>关闭原因 <input aria-label={`关闭原因 ${key}`} disabled={busy || readonly || uncertain} value={draft.reason}
          onChange={event => updateDraft(key, 'reason', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.reason.trim()} aria-label={`关闭提醒 ${key}`}
          onClick={() => void handle(item, 'close')}>关闭提醒</button></WorkspaceFormActions>
      </details>}
    </li>;
  })}</ul>; }
  return <ReminderWorkbench title="复盘到期行动" label="复盘到期行动" description="仅从当前身份最新复盘版本读取；确认、延后和关闭只记提醒处理，不会完成或修改原复盘行动，也不是后台推送。" refreshLabel="重新读取到期行动" busy={busy} error={error} onRefresh={()=>void refresh()}>
    {view && handling && <>
      {active.length ? rows(active) : <p>当前没有需要立即处理的复盘行动。</p>}
      {deferred.length > 0 && <details><summary>已延后（{deferred.length}）</summary>{rows(deferred)}</details>}
      {closed.length > 0 && <details><summary>已关闭提醒（{closed.length}）</summary>{rows(closed)}</details>}
    </>}
  </ReminderWorkbench>;
}
