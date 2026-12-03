import {ReminderWorkbench} from './ReminderWorkbench';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import { useEffect, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import { readDueMeetings, type DueMeeting } from './meetingDue';

type Choice = 'acknowledge' | 'snooze' | 'close' | 'reopen';
type Handling = { id: string; plan_id: string; candidate_id: string; choice: Choice;
  handled_ms: number; snoozed_until_ms: number | null; reason: string };
type AlertResponse = LedgerResponse & { meeting_alert_handling?: Handling[] | null };
type Draft = { until: string; reason: string };
const empty: Draft = { until: '', reason: '' };

export function MeetingDuePanel({ request, onOpenCandidate, readonly = false }: {
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse>;
  onOpenCandidate: (target: DueMeeting) => void;
  readonly?: boolean;
}) {
  const [due, setDue] = useState<DueMeeting[] | null>(null);
  const [handling, setHandling] = useState<Handling[] | null>(null);
  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [uncertain, setUncertain] = useState(false);
  async function refresh() {
    setBusy(true); setError('');
    try {
      const candidates = await readDueMeetings(request);
      const status = await request({ action: 'meeting_alert_view' }) as AlertResponse;
      if (!status.meeting_alert_handling) throw new Error('会议提醒处理历史未返回，不能把候选当作未读。');
      setDue(candidates);
      setHandling(status.meeting_alert_handling);
      setUncertain(false);
    } catch (failure) { setDue(null); setHandling(null); setError(String(failure)); }
    finally { setBusy(false); }
  }
  useEffect(() => { void refresh(); }, []);
  async function handle(item: DueMeeting, choice: Choice) {
    if (uncertain) { setError('上次会议提醒处理结果未确定，请先重新读取历史核对。'); return; }
    if (readonly) { setError('恢复资料库只读，不能写入提醒处理。'); return; }
    const key = `${item.planId}:${item.id}`;
    const draft = drafts[key] ?? empty;
    const until = choice === 'snooze' ? new Date(draft.until).getTime() : null;
    if (choice === 'snooze' && (until === null || !Number.isFinite(until) || until <= Date.now())) {
      setError('请选择将来的延后日期和时间。'); return;
    }
    if (choice === 'close' && !draft.reason.trim()) {
      setError('关闭提醒须写明原因；会议期间不会因此归档。'); return;
    }
    setBusy(true); setError('');
    try {
      const response = await request({ action: 'meeting_alert_handle', plan_id: item.planId,
        candidate_id: item.id, index: item.index, choice,
        snoozed_until_ms: until, reason: draft.reason.trim() }) as AlertResponse;
      if (!Array.isArray(response.meeting_alert_handling)) throw new Error('会议提醒处理未返回确认历史。');
      await refresh();
    } catch (failure) { setUncertain(true); setError(`会议提醒处理结果尚未确定，请重新读取历史后再操作：${String(failure)}`); setBusy(false); }
  }
  const latest = new Map<string, Handling>();
  for (const entry of handling ?? []) latest.set(`${entry.plan_id}:${entry.candidate_id}`, entry);
  const state = (item: DueMeeting) => latest.get(`${item.planId}:${item.id}`);
  const active = (due ?? []).filter(item => {
    const entry = state(item);
    return entry?.choice !== 'close' && !(entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > Date.now());
  });
  const deferred = (due ?? []).filter(item => state(item)?.choice === 'snooze' && (state(item)?.snoozed_until_ms ?? 0) > Date.now());
  const closed = (due ?? []).filter(item => state(item)?.choice === 'close');
  function updateDraft(key: string, field: keyof Draft, value: string) {
    setDrafts(previous => ({ ...previous, [key]: { ...(previous[key] ?? empty), [field]: value } }));
  }
  function rows(items: DueMeeting[]) { return <ul>{items.map(item => {
    const key = `${item.planId}:${item.id}`;
    const entry = state(item);
    const draft = drafts[key] ?? empty;
    return <li key={key} className="reminder-card"><div className="reminder-card-summary">
      <strong>{item.planLabel}</strong> · {item.periodLabel} · 到期 {new Date(item.dueMs).toLocaleDateString('zh-CN')}
      {item.backfilled && <span> · 历史补列</span>}
      <span> · {uncertain ? '处理待核对' : entry?.choice === 'close' ? '已关闭提醒' : entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > Date.now()
        ? `已延后至 ${new Date(entry.snoozed_until_ms!).toLocaleString('zh-CN')}` : entry?.choice === 'acknowledge' ? '已确认' : '未读'}</span>
      </div><WorkspaceFormActions>
      <button type="button" aria-label={`打开会议候选 ${item.id}`} onClick={() => onOpenCandidate(item)}>打开原期间</button>
      {entry?.choice === 'close' ? <button type="button" disabled={busy || readonly || uncertain} aria-label={`恢复会议提醒 ${key}`}
        onClick={() => void handle(item, 'reopen')}>恢复提醒</button> : <>
        {entry?.choice !== 'acknowledge' && <button type="button" disabled={busy || readonly || uncertain} aria-label={`确认会议提醒 ${key}`}
          onClick={() => void handle(item, 'acknowledge')}>确认已读</button>}
      </>}
      </WorkspaceFormActions>
      {entry?.choice!=='close'&&<details className="reminder-options" aria-label={`提醒处理选项 ${key}`}><WorkspaceDisclosureSummary>延后或关闭</WorkspaceDisclosureSummary>
        <label>延后至 <WorkspaceDateTimeField type="datetime-local" aria-label={`会议延后日期 ${key}`} disabled={busy || readonly} value={draft.until}
          onChange={event => updateDraft(key, 'until', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.until} aria-label={`延后会议提醒 ${key}`}
          onClick={() => void handle(item, 'snooze')}>延后</button></WorkspaceFormActions>
        <label>关闭原因 <input aria-label={`会议关闭原因 ${key}`} disabled={busy || readonly} value={draft.reason}
          onChange={event => updateDraft(key, 'reason', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.reason.trim()} aria-label={`关闭会议提醒 ${key}`}
          onClick={() => void handle(item, 'close')}>关闭提醒</button></WorkspaceFormActions>
      </details>}
    </li>;
  })}</ul>; }
  return <ReminderWorkbench title="月季会议到期" label="月季会议到期" description="只读当前身份有效计划下未归档的到期期间；历史补列不是当时发过通知。处理提醒不归档会议，也不自动生成结论。" refreshLabel="重新读取会议到期期间" busy={busy} error={error} onRefresh={()=>void refresh()}>
    {due && handling && <>
      {active.length ? rows(active) : <p>当前没有需要立即处理的会议期间。</p>}
      {deferred.length > 0 && <details><summary>已延后（{deferred.length}）</summary>{rows(deferred)}</details>}
      {closed.length > 0 && <details><summary>已关闭提醒（{closed.length}）</summary>{rows(closed)}</details>}
    </>}
  </ReminderWorkbench>;
}
