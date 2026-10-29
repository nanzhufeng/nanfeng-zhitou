import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'Event', 'MouseEvent', 'Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { HomeDuePanel, TermDepositDuePanel, readDueTermDeposits, readHomeDue } = await server.ssrLoadModule('/src/HomeDuePanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('matured deposits without a receipt become exact account due items while settled and future deposits do not', async () => {
  const now = Date.UTC(2026, 8, 29);
  const accounts = [{ id: 'account-a', label: '甲账户', currency: 'CNY' }, { id: 'account-b', label: '乙账户', currency: 'USD' }];
  const deposit = (id, account, currency, maturity, status, settled = false) => ({
    terms: { id, context: { account, currency }, principal: '100', maturity_ms: String(maturity) },
    settlement: settled ? { id: `settlement-${id}` } : null,
    projection: { status },
  });
  const result = await readDueTermDeposits(async operation => ({
    snapshot: { account: { id: operation.account } },
    term_deposits: operation.account === 'account-a' ? [
      deposit('due', 'account-a', 'CNY', now - 1000, 'matured_awaiting_receipt'),
      deposit('future', 'account-a', 'CNY', now + 1000, 'active'),
      deposit('settled', 'account-a', 'CNY', now - 1000, 'closed_matured', true),
    ] : [],
  }), accounts, now);
  assert.deepEqual(result.failed, []);
  assert.deepEqual(result.items.map(item => [item.accountId, item.depositId, item.dueMs]), [['account-a', 'due', now - 1000]]);
});

test('a failed or cross-account deposit read stays unverified without hiding other account dues', async () => {
  const now = Date.UTC(2026, 8, 29);
  const accounts = [{ id: 'bad', label: '失败账户', currency: 'CNY' }, { id: 'good', label: '正常账户', currency: 'USD' }];
  const result = await readDueTermDeposits(async operation => operation.account === 'bad'
    ? { snapshot: { account: { id: 'other' } }, term_deposits: [] }
    : { snapshot: { account: { id: 'good' } }, term_deposits: [{
      terms: { id: 'good-due', context: { account: 'good', currency: 'USD' }, principal: '10', maturity_ms: String(now - 1) },
      settlement: null, projection: { status: 'matured_awaiting_receipt' },
    }] }, accounts, now);
  assert.deepEqual(result.failed, ['失败账户']);
  assert.deepEqual(result.items.map(item => item.depositId), ['good-due']);
});

test('a mixed valid and wrong-account deposit response does not publish a partial trusted due list', async () => {
  const now = Date.UTC(2026, 8, 29);
  const result = await readDueTermDeposits(async () => ({
    snapshot: { account: { id: 'account-a' } },
    term_deposits: [
      { terms: { id: 'first', context: { account: 'account-a', currency: 'CNY' }, principal: '10', maturity_ms: String(now - 1) }, settlement: null, projection: { status: 'matured_awaiting_receipt' } },
      { terms: { id: 'foreign', context: { account: 'account-b', currency: 'CNY' }, principal: '20', maturity_ms: String(now - 1) }, settlement: null, projection: { status: 'matured_awaiting_receipt' } },
    ],
  }), [{ id: 'account-a', label: '甲账户', currency: 'CNY' }], now);
  assert.deepEqual(result.items, []);
  assert.deepEqual(result.failed, ['甲账户']);
});

test('alert center opens the exact matured deposit in its own account for human receipt review', async () => {
  const now = Date.now();
  const opened = [];
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(createElement(TermDepositDuePanel, {
      accounts: [{ id: 'account-a', label: '甲账户', currency: 'CNY' }],
      request: async () => ({ snapshot: { account: { id: 'account-a' } }, term_deposits: [{
        terms: { id: 'deposit-1', context: { account: 'account-a', currency: 'CNY' }, principal: '100', maturity_ms: String(now - 1000) },
        settlement: null, projection: { status: 'matured_awaiting_receipt' },
      }] }),
      onOpen: item => opened.push([item.accountId, item.depositId]),
    })));
    await act(async () => new Promise(resolve => setTimeout(resolve, 350)));
    assert.match(host.textContent, /甲账户.*到期未到账/);
    await act(async () => host.querySelector('button[aria-label="核对定存 deposit-1"]').click());
    assert.deepEqual(opened, [['account-a', 'deposit-1']]);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('home retains a proven matured deposit when other due sources fail', async () => {
  const now = Date.UTC(2026, 8, 29);
  const result = await readHomeDue(async operation => {
    if (operation.action !== 'term_deposit_read') throw new Error('other due source unavailable');
    return { snapshot: { account: { id: 'account-a' } }, term_deposits: [{
      terms: { id: 'deposit-1', context: { account: 'account-a', currency: 'CNY' }, principal: '100', maturity_ms: String(now - 1) },
      settlement: null, projection: { status: 'matured_awaiting_receipt' },
    }] };
  }, now, [{ id: 'account-a', label: '甲账户', currency: 'CNY' }]);
  assert.equal(result.items.length, 1);
  assert.match(result.items[0].title, /甲账户.*到期未到账.*deposit-1/);
  assert.equal(result.failed.length, 6);
});

test('home summarizes only active identity-owned due items and opens the existing alert center', async () => {
  const now = Date.now();
  const calls = [];
  const request = async operation => {
    calls.push(operation.action);
    if (operation.action === 'investment_review_view') return { investment_review_view: { returns: [], history: [
      { id: 'review-1', root: 'r', version: 1, draft: { body: { title: '旧版', actions: [{ id: 'old', text: '旧行动', due_ms: now - 100, state: 'planned' }] } } },
      { id: 'review-2', root: 'r', version: 2, draft: { body: { title: '新版', actions: [{ id: 'current', text: '核对公告', due_ms: now - 100, state: 'planned' }] } } },
    ] } };
    if (operation.action === 'review_alert_view') return { review_alert_handling: [] };
    if (operation.action === 'typed_decision_view') return { typed_decision_view: { decisions: [
      { id: 'decision-1', root: 'd', version: 1, draft: { body: { title: '复核投资决定', stage: 'decision', validation_ms: now - 100 } } },
      { id: 'plan-1', root: 'p', version: 1, draft: { body: { title: '未执行计划待核', stage: 'plan', validation_ms: now - 100 } } },
    ] } };
    if (operation.action === 'decision_alert_view') return { decision_alert_handling: [
      { decision_id: 'decision-1', choice: 'snooze', snoozed_until_ms: now + 86400000 },
    ] };
    if (operation.action === 'sell_followup_view') return { sell_followup_view: { now_ms: now, plan_states: [{ plan_id: 'plan-1', status: 'active' }], candidates: [
      { id: 'sell-1', plan_id: 'plan-1', status: 'due', report_id: null, due: { due_ms: now - 200, months: 3, local_date: '2026-09-27' }, anchor_active: true },
    ] } };
    if (operation.action === 'sell_alert_view') return { sell_alert_handling: [
      { candidate_id: 'sell-1', choice: 'close', snoozed_until_ms: null },
    ] };
    if (operation.action === 'meeting_view') return { meeting_view: { plan_states: [], selection: null } };
    if (operation.action === 'meeting_alert_view') return { meeting_alert_handling: [] };
    if (operation.action === 'watch_view') return { watch_view: { reports: [{ job: { id: 'job-1' }, notifications: [
      { id: 'notice-1', title: '观察标的有新事实', created_ms: now - 10 },
      { id: 'notice-2', title: '已关闭观察', created_ms: now - 10 },
    ] }], facts: [], handling: [{ notification_id: 'notice-2', kind: 'close' }] } };
    if (operation.action === 'fund_settlement_view') return { fund_settlement_view: { files: [], receipts: [
      { receipt: { preview: { id: 'receipt-1', file: { order_id: 'fund-order-1' } }, recorded_ms: now - 50 }, cash_status: 'cash_revised_or_reversed_review_required' },
      { receipt: { preview: { id: 'receipt-2', file: { order_id: 'fund-order-2' } }, recorded_ms: now - 50 }, cash_status: 'linked_current' },
    ] } };
    if (operation.action === 'fund_settlement_alert_view') return { fund_settlement_alert_handling: [] };
    throw new Error(`unexpected ${operation.action}`);
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  let opens = 0;
  try {
    await act(async () => root.render(createElement(HomeDuePanel, { request, onOpenAlerts: () => opens++ })));
    await act(async () => new Promise(resolve => setTimeout(resolve, 350)));
    assert.match(host.textContent, /4 项待处理/);
    assert.match(host.textContent, /计划.*未执行计划待核/);
    assert.match(host.textContent, /核对公告/);
    assert.match(host.textContent, /观察标的有新事实/);
    assert.match(host.textContent, /现金关联须复核/);
    assert.doesNotMatch(host.textContent, /旧行动|复核投资决定|已关闭观察/);
    assert.ok(calls.includes('meeting_view') && calls.includes('meeting_alert_view'));
    await act(async () => host.querySelector('button[aria-label="前往提醒中心处理待办"]').click());
    assert.equal(opens, 1);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('home does not turn an unavailable source into a false zero', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(createElement(HomeDuePanel, { request: async operation => {
      if (operation.action === 'watch_view') throw new Error('watch unavailable');
      if (operation.action === 'investment_review_view') return { investment_review_view: { returns: [], history: [] } };
      if (operation.action === 'review_alert_view') return { review_alert_handling: [] };
      if (operation.action === 'typed_decision_view') return { typed_decision_view: { decisions: [] } };
      if (operation.action === 'decision_alert_view') return { decision_alert_handling: [] };
      if (operation.action === 'sell_followup_view') return { sell_followup_view: { now_ms: Date.now(), plan_states: [], candidates: [] } };
      if (operation.action === 'sell_alert_view') return { sell_alert_handling: [] };
      if (operation.action === 'meeting_view') return { meeting_view: { plan_states: [], selection: null } };
      if (operation.action === 'meeting_alert_view') return { meeting_alert_handling: [] };
      if (operation.action === 'fund_settlement_view') return { fund_settlement_view: { files: [], receipts: [] } };
      if (operation.action === 'fund_settlement_alert_view') return { fund_settlement_alert_handling: [] };
      throw new Error('unexpected');
    }, onOpenAlerts() {} })));
    await act(async () => new Promise(resolve => setTimeout(resolve, 350)));
    assert.match(host.textContent, /1 类来源未核对/);
    assert.doesNotMatch(host.textContent, /当前没有待办/);
    assert.doesNotMatch(host.textContent, /0 项待处理/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('leaving home immediately after sign-in does not enqueue stale due reads', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const calls = [];
  await act(async () => root.render(createElement(HomeDuePanel, {
    request: async operation => { calls.push(operation.action); throw new Error('must not read'); },
    onOpenAlerts() {},
  })));
  await act(async () => root.unmount()); host.remove();
  await new Promise(resolve => setTimeout(resolve, 350));
  assert.deepEqual(calls, []);
});

test('home and alert center reread matured deposits when the current identity account list arrives', async () => {
  const account = { id: 'late-account', label: '稍后载入账户', currency: 'CNY' };
  const calls = [];
  const request = async operation => {
    if (operation.action !== 'term_deposit_read') throw new Error('other due source unavailable');
    calls.push(operation.account);
    return { snapshot: { account: { id: account.id } }, term_deposits: [{
      terms: { id: 'late-deposit', context: { account: account.id, currency: account.currency }, principal: '100', maturity_ms: String(Date.now() - 1000) },
      settlement: null, projection: { status: 'matured_awaiting_receipt' },
    }] };
  };
  for (const Panel of [HomeDuePanel, TermDepositDuePanel]) {
    const host = document.createElement('div'); document.body.append(host);
    const root = createRoot(host);
    const props = { request, accounts: [], onOpenAlerts() {}, onOpen() {} };
    try {
      await act(async () => root.render(createElement(Panel, props)));
      await act(async () => new Promise(resolve => setTimeout(resolve, 350)));
      assert.doesNotMatch(host.textContent, /late-deposit/);
      await act(async () => root.render(createElement(Panel, { ...props, accounts: [account] })));
      await act(async () => new Promise(resolve => setTimeout(resolve, 350)));
      assert.match(host.textContent, /late-deposit/);
    } finally { await act(async () => root.unmount()); host.remove(); }
  }
  assert.deepEqual(calls, [account.id, account.id]);
});

test('an older account read cannot overwrite the alert center after its account list changes', async () => {
  const a = { id: 'account-a', label: '旧账户', currency: 'CNY' };
  const b = { id: 'account-b', label: '新账户', currency: 'CNY' };
  const pending = new Map();
  const request = operation => new Promise(resolve => pending.set(operation.account, resolve));
  const response = (account, id) => ({ snapshot: { account: { id: account.id } }, term_deposits: [{
    terms: { id, context: { account: account.id, currency: account.currency }, principal: '100', maturity_ms: String(Date.now() - 1000) },
    settlement: null, projection: { status: 'matured_awaiting_receipt' },
  }] });
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(createElement(TermDepositDuePanel, { request, accounts: [a], onOpen() {} })));
    await act(async () => new Promise(resolve => setTimeout(resolve, 350)));
    assert.ok(pending.has(a.id));
    await act(async () => root.render(createElement(TermDepositDuePanel, { request, accounts: [b], onOpen() {} })));
    await act(async () => new Promise(resolve => setTimeout(resolve, 350)));
    assert.ok(pending.has(b.id));
    await act(async () => pending.get(b.id)(response(b, 'new-deposit')));
    assert.match(host.textContent, /new-deposit/);
    await act(async () => pending.get(a.id)(response(a, 'old-deposit')));
    assert.match(host.textContent, /new-deposit/);
    assert.doesNotMatch(host.textContent, /old-deposit/);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
