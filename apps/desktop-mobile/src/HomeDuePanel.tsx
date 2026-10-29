import { useEffect, useRef, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import type { DepositView } from './TermDepositPanel';
import { collectDueReviewActions } from './reviewDue';
import { collectDueDecisions } from './decisionDue';
import { collectDueSellFollowups } from './sellFollowupDue';
import { readDueMeetings } from './meetingDue';
import { brokenFundSettlements } from './FundSettlementAlertPanel';
import type { SettlementView } from './FundSettlementPanel';
import {isActiveReminder} from './reminderPresentation';
export {isActiveReminder} from './reminderPresentation';

type Request = (operation: Record<string, unknown>) => Promise<LedgerResponse>;
type Reminder = { title: string; source: string; dueMs: number };
type Result = { items: Reminder[]; failed: string[] };
type Handling = { choice?: string; snoozed_until_ms?: number | null };
type Notice = { id: string; title: string; created_ms?: number };
export type DueTermAccount = { id: string; label: string; currency: string };
export type DueTermDeposit = { accountId: string; accountLabel: string; currency: string; depositId: string; principal: string; dueMs: number };

export async function readDueTermDeposits(request: Request, accounts: DueTermAccount[], nowMs = Date.now()): Promise<{ items: DueTermDeposit[]; failed: string[] }> {
  const items: DueTermDeposit[] = [];
  const failed: string[] = [];
  for (const account of accounts) {
    try {
      const result = await request({ action: 'term_deposit_read', account: account.id }) as LedgerResponse & { term_deposits?: DepositView[] | null };
      if (result.snapshot?.account.id !== account.id || !Array.isArray(result.term_deposits)) throw new Error('定存读取回包与账户不一致');
      const accountItems: DueTermDeposit[] = [];
      for (const row of result.term_deposits) {
        const dueMs = Number(row.terms.maturity_ms);
        if (row.terms.context.account !== account.id || row.terms.context.currency !== account.currency
          || !Number.isSafeInteger(dueMs) || dueMs < 0) throw new Error('定存条款与账户不一致');
        if (row.projection.status === 'matured_awaiting_receipt' && row.settlement === null && dueMs <= nowMs) {
          accountItems.push({ accountId: account.id, accountLabel: account.label, currency: account.currency,
            depositId: row.terms.id, principal: row.terms.principal, dueMs });
        }
      }
      items.push(...accountItems);
    } catch { failed.push(account.label); }
  }
  return { items: items.sort((a, b) => a.dueMs - b.dueMs || a.accountId.localeCompare(b.accountId) || a.depositId.localeCompare(b.depositId)), failed };
}

async function readPair<T>(request: Request, viewAction: string, viewKey: string,
  handlingAction: string, handlingKey: string): Promise<[T, Record<string, unknown>[]]> {
  const view = await request({ action: viewAction }) as Record<string, unknown>;
  if (!view[viewKey]) throw new Error(`${viewAction} 未返回`);
  const status = await request({ action: handlingAction }) as Record<string, unknown>;
  if (!Array.isArray(status[handlingKey])) throw new Error(`${handlingAction} 未返回`);
  return [view[viewKey] as T, status[handlingKey] as Record<string, unknown>[]];
}

export async function readHomeDue(request: Request, nowMs = Date.now(), accounts: DueTermAccount[] = []): Promise<Result> {
  const terms = readDueTermDeposits(request, accounts, nowMs);
  const sources: [string, () => Promise<Reminder[]>][] = [
    ['复盘', async () => {
      const [view, handling] = await readPair<NonNullable<LedgerResponse['investment_review_view']>>(
        request, 'investment_review_view', 'investment_review_view', 'review_alert_view', 'review_alert_handling');
      const latest = new Map(handling.map(entry => [`${entry.review_id}:${entry.action_id}`, entry as Handling]));
      return collectDueReviewActions(view.history, nowMs)
        .filter(item => isActiveReminder(latest.get(`${item.reviewId}:${item.actionId}`), nowMs))
        .map(item => ({ source: '复盘', title: item.text, dueMs: item.dueMs }));
    }],
    ['决定', async () => {
      const [view, handling] = await readPair<NonNullable<LedgerResponse['typed_decision_view']>>(
        request, 'typed_decision_view', 'typed_decision_view', 'decision_alert_view', 'decision_alert_handling');
      const latest = new Map(handling.map(entry => [String(entry.decision_id), entry as Handling]));
      return collectDueDecisions(view.decisions, nowMs)
        .filter(item => isActiveReminder(latest.get(item.id), nowMs))
        .map(item => ({ source: item.stage === 'plan' ? '计划' : '决定', title: item.title, dueMs: item.dueMs }));
    }],
    ['卖后', async () => {
      const [view, handling] = await readPair<NonNullable<LedgerResponse['sell_followup_view']>>(
        request, 'sell_followup_view', 'sell_followup_view', 'sell_alert_view', 'sell_alert_handling');
      const latest = new Map(handling.map(entry => [String(entry.candidate_id), entry as Handling]));
      return collectDueSellFollowups(view)
        .filter(item => isActiveReminder(latest.get(item.id), nowMs))
        .map(item => ({ source: '卖后', title: `${item.months} 个月卖后复盘 · ${item.planId}`, dueMs: item.dueMs }));
    }],
    ['会议', async () => {
      const due = await readDueMeetings(request);
      const status = await request({ action: 'meeting_alert_view' }) as Record<string, unknown>;
      if (!Array.isArray(status.meeting_alert_handling)) throw new Error('meeting_alert_view 未返回');
      const latest = new Map((status.meeting_alert_handling as Record<string, unknown>[])
        .map(entry => [`${entry.plan_id}:${entry.candidate_id}`, entry as Handling]));
      return due.filter(item => isActiveReminder(latest.get(`${item.planId}:${item.id}`), nowMs))
        .map(item => ({ source: '会议', title: `${item.planLabel} · ${item.periodLabel}`, dueMs: item.dueMs }));
    }],
    ['本地观察', async () => {
      const response = await request({ action: 'watch_view' });
      if (!response.watch_view || !Array.isArray(response.watch_view.reports) || !Array.isArray(response.watch_view.handling))
        throw new Error('watch_view 未返回完整本地提醒');
      const latest = new Map(response.watch_view.handling.map(entry => [String(entry.notification_id), entry]));
      return response.watch_view.reports.flatMap(report => ((report.notifications ?? []) as Notice[])
        .filter(notification => {
          const entry = latest.get(String(notification.id));
          return entry?.kind !== 'close' && !(entry?.kind === 'snooze' && Number(entry.snoozed_until_ms) > nowMs);
        })
        .map(notification => ({ source: '本地观察', title: String(notification.title),
          dueMs: Number(notification.created_ms) || nowMs })));
    }],
    ['基金结算', async () => {
      const [view, handling] = await readPair<SettlementView>(request,
        'fund_settlement_view', 'fund_settlement_view',
        'fund_settlement_alert_view', 'fund_settlement_alert_handling');
      const latest = new Map(handling.map(entry => [String(entry.receipt_id), entry as Handling]));
      return brokenFundSettlements(view)
        .filter(row => isActiveReminder(latest.get(row.receipt.preview.id), nowMs))
        .map(row => ({ source: '基金结算', title: `现金关联须复核 · 订单 ${row.receipt.preview.file.order_id}`,
          dueMs: row.receipt.recorded_ms }));
    }],
  ];
  const settled = await Promise.allSettled(sources.map(([, read]) => read()));
  const termDue = await terms;
  return {
    items: [...settled.flatMap(result => result.status === 'fulfilled' ? result.value : []),
      ...termDue.items.map(item => ({ source: '定期存款', title: `${item.accountLabel} · 到期未到账，核对原定存 ${item.depositId}`, dueMs: item.dueMs }))]
      .sort((a, b) => a.dueMs - b.dueMs || a.source.localeCompare(b.source) || a.title.localeCompare(b.title)),
    failed: [...settled.flatMap((result, index) => result.status === 'rejected' ? [sources[index][0]] : []),
      ...termDue.failed.map(label => `定期存款·${label}`)],
  };
}

export function HomeDuePanel({ request, onOpenAlerts, accounts = [] }: { request: Request; onOpenAlerts: () => void; accounts?: DueTermAccount[] }) {
  const [result, setResult] = useState<Result | null>(null);
  const [busy, setBusy] = useState(false);
  const generation = useRef(0);
  const accountKey = JSON.stringify(accounts.map(({ id, label, currency }) => [id, label, currency]));
  async function refresh() {
    const attempt = ++generation.current;
    setBusy(true);
    try { const next = await readHomeDue(request, Date.now(), accounts); if (attempt === generation.current) setResult(next); }
    catch { if (attempt === generation.current) setResult({ items: [], failed: ['全部'] }); }
    finally { if (attempt === generation.current) setBusy(false); }
  }
  // Let the freshly unlocked identity and its primary account summary settle first.
  // A quick route change must not queue five stale background reads behind the next page.
  useEffect(() => {
    setResult(null);
    const timer = window.setTimeout(() => void refresh(), 300);
    return () => { window.clearTimeout(timer); generation.current++; };
  }, [accountKey]);
  return <section aria-label="首页真实待办" className="workspace-panel">
    <h2>今日待办</h2>
    <p>仅汇总当前身份已到期、未关闭或未延后的本地事项；不是后台通知，也不代表原事项已完成。</p>
    {busy && <p role="status">正在核对当前身份待办…</p>}
    {result && <>
      <p><strong>{result.failed.length > 0 ? result.items.length > 0 ? `已核对 ${result.items.length} 项待处理` : '待办数量未核对' : `${result.items.length} 项待处理`}</strong>{result.failed.length > 0 && ` · ${result.failed.length} 类来源未核对（${result.failed.join('、')}）`}</p>
      {result.items.length === 0 && result.failed.length === 0 && <p>当前没有待办。</p>}
      {result.items.length > 0 && <ul>{result.items.slice(0, 4).map((item, index) =>
        <li key={`${item.source}:${item.dueMs}:${index}`}><strong>{item.source}</strong> · {item.title}</li>)}</ul>}
      {result.items.length > 4 && <p>另有 {result.items.length - 4} 项，请到提醒中心查看。</p>}
    </>}
    <button type="button" className="secondary" aria-label="前往提醒中心处理待办" onClick={onOpenAlerts}>前往提醒中心</button>
    <button type="button" className="secondary" disabled={busy} onClick={() => void refresh()}>重新核对</button>
  </section>;
}

export function TermDepositDuePanel({ request, accounts, onOpen }: {
  request: Request; accounts: DueTermAccount[]; onOpen: (item: DueTermDeposit) => void;
}) {
  const [result, setResult] = useState<{ items: DueTermDeposit[]; failed: string[] } | null>(null);
  const [busy, setBusy] = useState(false);
  const generation = useRef(0);
  const accountKey = JSON.stringify(accounts.map(({ id, label, currency }) => [id, label, currency]));
  async function refresh() {
    const attempt = ++generation.current;
    setBusy(true);
    try { const next = await readDueTermDeposits(request, accounts); if (attempt === generation.current) setResult(next); }
    catch { if (attempt === generation.current) setResult({ items: [], failed: accounts.map(account => account.label) }); }
    finally { if (attempt === generation.current) setBusy(false); }
  }
  useEffect(() => {
    setResult(null);
    const timer = window.setTimeout(() => void refresh(), 300);
    return () => { window.clearTimeout(timer); generation.current++; };
  }, [accountKey]);
  return <section aria-label="定存到期待核对" className="workspace-panel">
    <h2>定期存款到期待核对</h2>
    <p>只列当前身份账本中已到期、尚无结清到账回执的定存。到期不等于已到账；请回原账户核对现金与凭证。</p>
    {busy && <p role="status">正在核对当前身份定存…</p>}
    {result && <>
      <p>{result.items.length} 笔待核对{result.failed.length > 0 && ` · ${result.failed.length} 个账户未核对（${result.failed.join('、')}）`}</p>
      {!result.items.length && !result.failed.length && <p>当前没有到期未到账的定存。</p>}
      {result.items.map(item => <article key={`${item.accountId}:${item.depositId}`}>
        <strong>{item.accountLabel} · 到期未到账</strong>
        <p>本金 {item.principal} {item.currency} · 合同到期 {new Date(item.dueMs).toISOString()} · 定存 {item.depositId}</p>
        <button type="button" aria-label={`核对定存 ${item.depositId}`} onClick={() => onOpen(item)}>到原账户核对现金与定存</button>
      </article>)}
    </>}
    <button type="button" className="secondary" disabled={busy} onClick={() => void refresh()}>重新核对定存</button>
  </section>;
}
