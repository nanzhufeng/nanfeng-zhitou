import {ReminderWorkbench} from './ReminderWorkbench';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import { useEffect, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import type { SellFollowupView } from './SellFollowupPanel';
import { collectDueSellFollowups, type DueSellFollowup } from './sellFollowupDue';

type Choice = 'acknowledge' | 'snooze' | 'close' | 'reopen';
type Handling = { id: string; candidate_id: string; choice: Choice;
  handled_ms: number; snoozed_until_ms: number | null; reason: string };
type AlertResponse = LedgerResponse & { sell_alert_handling?: Handling[] | null };
type Draft = { until: string; reason: string };
const empty: Draft = { until: '', reason: '' };

export function SellFollowupDuePanel({ request, onOpenCandidate, readonly = false }: {
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse>;
  onOpenCandidate: (candidateId: string) => void;
  readonly?: boolean;
}) {
  const [view, setView] = useState<SellFollowupView | null>(null);
  const [handling, setHandling] = useState<Handling[] | null>(null);
  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [uncertain, setUncertain] = useState(false);
  async function refresh() {
    setBusy(true); setError('');
    try {
      const response = await request({ action: 'sell_followup_view' });
      if (!response.sell_followup_view) throw new Error('卖后跟踪未返回，无法判断到期候选。');
      const status = await request({ action: 'sell_alert_view' }) as AlertResponse;
      if (!Array.isArray(status.sell_alert_handling)) throw new Error('卖后提醒处理历史未返回，不能把候选当作未读。');
      setView(response.sell_followup_view);
      setHandling(status.sell_alert_handling);
      setUncertain(false);
    } catch (failure) { setView(null); setHandling(null); setError(String(failure)); }
    finally { setBusy(false); }
  }
  useEffect(() => { void refresh(); }, []);
  async function handle(item: DueSellFollowup, choice: Choice) {
    if (uncertain) { setError('上次卖后提醒处理结果未确定，请先重新读取历史核对。'); return; }
    if (readonly) { setError('恢复资料库只读，不能写入提醒处理。'); return; }
    const draft = drafts[item.id] ?? empty;
    const until = choice === 'snooze' ? new Date(draft.until).getTime() : null;
    if (choice === 'snooze' && (until === null || !Number.isFinite(until) || until <= Date.now())) {
      setError('请选择将来的延后日期和时间。'); return;
    }
    if (choice === 'close' && !draft.reason.trim()) {
      setError('关闭提醒须写明原因；卖后报告不会因此归档。'); return;
    }
    setBusy(true); setUncertain(true); setError('');
    try {
      const response = await request({ action: 'sell_alert_handle', candidate_id: item.id,
        choice, snoozed_until_ms: until, reason: draft.reason.trim() }) as AlertResponse;
      if (!Array.isArray(response.sell_alert_handling)) throw new Error('卖后提醒处理未返回确认历史。');
      await refresh();
    } catch (failure) { setUncertain(true); setError(`卖后提醒处理结果尚未确定，请重新读取历史后再操作：${String(failure)}`); setBusy(false); }
  }
  const due = view ? collectDueSellFollowups(view) : [];
  const latest = new Map<string, Handling>();
  for (const entry of handling ?? []) latest.set(entry.candidate_id, entry);
  const state = (item: DueSellFollowup) => latest.get(item.id);
  const active = due.filter(item => {
    const entry = state(item);
    return entry?.choice !== 'close' && !(entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > Date.now());
  });
  const deferred = due.filter(item => state(item)?.choice === 'snooze' && (state(item)?.snoozed_until_ms ?? 0) > Date.now());
  const closed = due.filter(item => state(item)?.choice === 'close');
  function updateDraft(id: string, field: keyof Draft, value: string) {
    setDrafts(previous => ({ ...previous, [id]: { ...(previous[id] ?? empty), [field]: value } }));
  }
  function rows(items: DueSellFollowup[]) { return <ul>{items.map(item => {
    const entry = state(item);
    const draft = drafts[item.id] ?? empty;
    return <li key={item.id} className="reminder-card"><div className="reminder-card-summary">
      <strong>{item.months} 个月卖后复盘</strong> · {item.localDate} · 计划 {item.planId}
      {!item.anchorActive && <span> · 原成交关联已失效，须人工核对</span>}
      <span> · {uncertain ? '处理待核对' : entry?.choice === 'close' ? '已关闭提醒' : entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > Date.now()
        ? `已延后至 ${new Date(entry.snoozed_until_ms!).toLocaleString('zh-CN')}` : entry?.choice === 'acknowledge' ? '已确认' : '未读'}</span>
      </div><WorkspaceFormActions>
      <button type="button" aria-label={`打开卖后候选 ${item.id}`} onClick={() => onOpenCandidate(item.id)}>打开原计划</button>
      {entry?.choice === 'close' ? <button type="button" disabled={busy || readonly || uncertain} aria-label={`恢复卖后提醒 ${item.id}`}
        onClick={() => void handle(item, 'reopen')}>恢复提醒</button> : <>
        {entry?.choice !== 'acknowledge' && <button type="button" disabled={busy || readonly || uncertain} aria-label={`确认卖后提醒 ${item.id}`}
          onClick={() => void handle(item, 'acknowledge')}>确认已读</button>}
      </>}
      </WorkspaceFormActions>
      {entry?.choice!=='close'&&<details className="reminder-options" aria-label={`提醒处理选项 ${item.id}`}><WorkspaceDisclosureSummary>延后或关闭</WorkspaceDisclosureSummary>
        <label>延后至 <WorkspaceDateTimeField type="datetime-local" aria-label={`卖后延后日期 ${item.id}`} disabled={busy || readonly || uncertain} value={draft.until}
          onChange={event => updateDraft(item.id, 'until', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.until} aria-label={`延后卖后提醒 ${item.id}`}
          onClick={() => void handle(item, 'snooze')}>延后</button></WorkspaceFormActions>
        <label>关闭原因 <input aria-label={`卖后关闭原因 ${item.id}`} disabled={busy || readonly || uncertain} value={draft.reason}
          onChange={event => updateDraft(item.id, 'reason', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.reason.trim()} aria-label={`关闭卖后提醒 ${item.id}`}
          onClick={() => void handle(item, 'close')}>关闭提醒</button></WorkspaceFormActions>
      </details>}
    </li>;
  })}</ul>; }
  return <ReminderWorkbench title="卖后跟踪到期" label="卖后跟踪到期" description="仅列当前身份有效计划下未出确认报告的到期候选；处理提醒不归档报告、不评价卖出，也不是后台通知。" refreshLabel="重新读取卖后到期候选" busy={busy} error={error} onRefresh={()=>void refresh()}>
    {view && handling && <>
      {active.length ? rows(active) : <p>当前没有需要立即处理的卖后跟踪候选。</p>}
      {deferred.length > 0 && <details><summary>已延后（{deferred.length}）</summary>{rows(deferred)}</details>}
      {closed.length > 0 && <details><summary>已关闭提醒（{closed.length}）</summary>{rows(closed)}</details>}
    </>}
  </ReminderWorkbench>;
}
