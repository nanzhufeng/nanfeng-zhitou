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
const { FundSettlementAlertPanel } = await server.ssrLoadModule('/src/FundSettlementAlertPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('broken cash settlement can be opened by exact receipt and handling survives remount', async () => {
  const opened = [], writes = [];
  let history = [];
  const view = { files: [], receipts: [
    { receipt: { preview: { id: 'receipt-good', file: { order_id: 'order-good', wire: { source: 'bank', source_ref: 'good' } } }, recorded_ms: 10 }, cash_status: 'linked_current' },
    { receipt: { preview: { id: 'receipt-broken', file: { order_id: 'order-broken', wire: { source: 'bank', source_ref: 'broken' } } }, recorded_ms: 20 }, cash_status: 'cash_revised_or_reversed_review_required' },
  ] };
  const request = async operation => {
    if (operation.action === 'fund_settlement_view') return { fund_settlement_view: view };
    if (operation.action === 'fund_settlement_alert_view') return { fund_settlement_alert_handling: history };
    assert.equal(operation.action, 'fund_settlement_alert_handle');
    writes.push(operation);
    history = [...history, { id: `handling-${history.length}`, receipt_id: operation.receipt_id,
      choice: operation.choice, handled_ms: Date.now(), snoozed_until_ms: operation.snoozed_until_ms,
      reason: operation.reason }];
    return { fund_settlement_alert_handling: history };
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  await act(async () => root.render(createElement(FundSettlementAlertPanel, { request, onOpenReceipt: id => opened.push(id) })));
  assert.match(host.textContent, /order-broken/);
  assert.doesNotMatch(host.textContent, /order-good/);
  await act(async () => host.querySelector('button[aria-label="打开基金结算回执 receipt-broken"]').click());
  assert.deepEqual(opened, ['receipt-broken']);
  await act(async () => host.querySelector('button[aria-label="确认基金结算提醒 receipt-broken"]').click());
  assert.deepEqual([writes[0].receipt_id, writes[0].choice], ['receipt-broken', 'acknowledge']);
  assert.match(host.textContent, /已确认/);
  await act(async () => root.unmount()); host.remove();
  const reopened = document.createElement('div'); document.body.append(reopened);
  const root2 = createRoot(reopened);
  await act(async () => root2.render(createElement(FundSettlementAlertPanel, { request, onOpenReceipt: id => opened.push(id), readonly: true })));
  assert.match(reopened.textContent, /已确认/);
  assert.equal(reopened.querySelector('button[aria-label="延后基金结算提醒 receipt-broken"]').disabled, true);
  await act(async () => root2.unmount()); reopened.remove();
});

test('lost handling reply blocks another write until exact history is reread', async () => {
  let writes = 0;
  let history = [];
  const request = async operation => {
    if (operation.action === 'fund_settlement_view') return { fund_settlement_view: { files: [], receipts: [
      { receipt: { preview: { id: 'receipt-uncertain', file: { order_id: 'order-1', wire: { source: 'bank', source_ref: '1' } } }, recorded_ms: 20 },
        cash_status: 'cash_revised_or_reversed_review_required' },
    ] } };
    if (operation.action === 'fund_settlement_alert_view') return { fund_settlement_alert_handling: history };
    assert.equal(operation.action, 'fund_settlement_alert_handle');
    writes++;
    history = [{ id: 'saved', receipt_id: 'receipt-uncertain', choice: 'acknowledge',
      handled_ms: Date.now(), snoozed_until_ms: null, reason: '' }];
    throw new Error('reply lost after commit');
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(createElement(FundSettlementAlertPanel, { request, onOpenReceipt() {} })));
    await act(async () => host.querySelector('button[aria-label="确认基金结算提醒 receipt-uncertain"]').click());
    assert.match(host.textContent, /结果尚未确定/);
    assert.equal(host.querySelector('button[aria-label="确认基金结算提醒 receipt-uncertain"]').disabled, true);
    assert.equal(writes, 1);
    await act(async () => host.querySelector('button').click());
    assert.match(host.textContent, /已确认/);
    assert.equal(writes, 1);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
