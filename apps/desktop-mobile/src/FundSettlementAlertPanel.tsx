import {ReminderWorkbench} from './ReminderWorkbench';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import { useEffect, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import type { SettlementView } from './FundSettlementPanel';

type Choice = 'acknowledge' | 'snooze' | 'close' | 'reopen';
type Handling = { id: string; receipt_id: string; choice: Choice; handled_ms: number;
  snoozed_until_ms: number | null; reason: string };
type Draft = { until: string; reason: string };
const empty: Draft = { until: '', reason: '' };

export function brokenFundSettlements(view: SettlementView) {
  return view.receipts.filter(row => row.cash_status === 'cash_revised_or_reversed_review_required');
}

export function FundSettlementAlertPanel({ request, onOpenReceipt, readonly = false }: {
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse>;
  onOpenReceipt: (receiptId: string) => void;
  readonly?: boolean;
}) {
  const [view, setView] = useState<SettlementView | null>(null);
  const [handling, setHandling] = useState<Handling[] | null>(null);
  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [uncertain, setUncertain] = useState(false);
  async function refresh() {
    setBusy(true); setError('');
    try {
      const source = await request({ action: 'fund_settlement_view' });
      if (!source.fund_settlement_view) throw new Error('基金结算回执未返回，不能判断现金关联。');
      const status = await request({ action: 'fund_settlement_alert_view' }) as LedgerResponse & {
        fund_settlement_alert_handling?: Handling[] | null };
      if (!Array.isArray(status.fund_settlement_alert_handling)) throw new Error('基金结算提醒历史未返回。');
      setView(source.fund_settlement_view);
      setHandling(status.fund_settlement_alert_handling);
      setUncertain(false);
    } catch (failure) { setView(null); setHandling(null); setError(String(failure)); }
    finally { setBusy(false); }
  }
  useEffect(() => { void refresh(); }, []);
  async function handle(receiptId: string, choice: Choice) {
    if (uncertain) { setError('上次处理回执未确定，请先重新核对提醒历史。'); return; }
    if (readonly) { setError('恢复资料库只读，不能写入提醒处理。'); return; }
    const draft = drafts[receiptId] ?? empty;
    const until = choice === 'snooze' ? new Date(draft.until).getTime() : null;
    if (choice === 'snooze' && (!Number.isFinite(until) || until! <= Date.now())) {
      setError('请选择将来的延后日期和时间。'); return;
    }
    if (choice === 'close' && !draft.reason.trim()) {
      setError('关闭提醒须写明原因；原现金关联不会因此修复。'); return;
    }
    setBusy(true); setError('');
    try {
      const response = await request({ action: 'fund_settlement_alert_handle', receipt_id: receiptId,
        choice, snoozed_until_ms: until, reason: draft.reason.trim() }) as LedgerResponse & {
        fund_settlement_alert_handling?: Handling[] | null };
      if (!Array.isArray(response.fund_settlement_alert_handling)) throw new Error('处理回执未返回，先重读历史核对。');
      await refresh();
    } catch (failure) { setUncertain(true); setError(`处理结果尚未确定，请重新核对历史后再操作：${String(failure)}`); setBusy(false); }
  }
  const latest = new Map<string, Handling>();
  for (const entry of handling ?? []) latest.set(entry.receipt_id, entry);
  const now = Date.now();
  const rows = view ? brokenFundSettlements(view) : [];
  const active = rows.filter(row => {
    const entry = latest.get(row.receipt.preview.id);
    return entry?.choice !== 'close' && !(entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > now);
  });
  const deferred = rows.filter(row => latest.get(row.receipt.preview.id)?.choice === 'snooze'
    && (latest.get(row.receipt.preview.id)?.snoozed_until_ms ?? 0) > now);
  const closed = rows.filter(row => latest.get(row.receipt.preview.id)?.choice === 'close');
  function updateDraft(id: string, field: keyof Draft, value: string) {
    setDrafts(previous => ({ ...previous, [id]: { ...(previous[id] ?? empty), [field]: value } }));
  }
  function list(items: typeof rows) { return <ul>{items.map(row => {
    const id = row.receipt.preview.id;
    const entry = latest.get(id);
    const draft = drafts[id] ?? empty;
    const source = row.receipt.preview.file.wire;
    return <li key={id} className="reminder-card"><div className="reminder-card-summary">
      <strong>基金结算现金关联须复核</strong> · 回执 {id} · 订单 {row.receipt.preview.file.order_id}
      <span> · 来源 {source?.source ?? '未知'} / {source?.source_ref ?? '未知'}</span>
      <span> · {uncertain ? '处理待核对' : entry?.choice === 'close' ? '已关闭提醒' : entry?.choice === 'snooze' && (entry.snoozed_until_ms ?? 0) > now
        ? `已延后至 ${new Date(entry.snoozed_until_ms!).toLocaleString('zh-CN')}` : entry?.choice === 'acknowledge' ? '已确认' : '未读'}</span>
      </div><WorkspaceFormActions>
      <button type="button" aria-label={`打开基金结算回执 ${id}`} onClick={() => onOpenReceipt(id)}>打开原回执</button>
      {entry?.choice === 'close' ? <button type="button" disabled={busy || readonly || uncertain}
        aria-label={`恢复基金结算提醒 ${id}`} onClick={() => void handle(id, 'reopen')}>恢复提醒</button> : <>
        {entry?.choice !== 'acknowledge' && <button type="button" disabled={busy || readonly || uncertain}
          aria-label={`确认基金结算提醒 ${id}`} onClick={() => void handle(id, 'acknowledge')}>确认已读</button>}
      </>}
      </WorkspaceFormActions>
      {entry?.choice!=='close'&&<details className="reminder-options" aria-label={`提醒处理选项 ${id}`}><WorkspaceDisclosureSummary>延后或关闭</WorkspaceDisclosureSummary>
        <label>延后至 <WorkspaceDateTimeField type="datetime-local" aria-label={`基金结算延后日期 ${id}`} disabled={busy || readonly}
          value={draft.until} onChange={event => updateDraft(id, 'until', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.until} aria-label={`延后基金结算提醒 ${id}`}
          onClick={() => void handle(id, 'snooze')}>延后</button></WorkspaceFormActions>
        <label>关闭原因 <input aria-label={`基金结算关闭原因 ${id}`} disabled={busy || readonly}
          value={draft.reason} onChange={event => updateDraft(id, 'reason', event.target.value)}/></label>
        <WorkspaceFormActions>        <button type="button" disabled={busy || readonly || uncertain || !draft.reason.trim()} aria-label={`关闭基金结算提醒 ${id}`}
          onClick={() => void handle(id, 'close')}>关闭提醒</button></WorkspaceFormActions>
      </details>}
    </li>;
  })}</ul>; }
  return <ReminderWorkbench title="基金结算现金关联待复核" label="基金结算现金关联待复核" description="只列当前身份已衔接但现金后来修订或冲销的回执。确认、延后或关闭仅处理提醒，不修复原关联或改变基金、现金记录。" refreshLabel="重新核对基金结算" busy={busy} error={error} onRefresh={()=>void refresh()}>
    {view && handling && <>
      {active.length ? list(active) : <p>当前没有需立即复核的基金结算现金关联。</p>}
      {deferred.length > 0 && <details><summary>已延后（{deferred.length}）</summary>{list(deferred)}</details>}
      {closed.length > 0 && <details><summary>已关闭提醒（{closed.length}）</summary>{list(closed)}</details>}
    </>}
  </ReminderWorkbench>;
}
