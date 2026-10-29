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
const { LiabilityOverview } = await server.ssrLoadModule('/src/LiabilityOverview.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

const known = { currency: 'USD', at_ms: 200, known_ms: 200, asset_fingerprint: 'asset-source-1',
  asset_total: '1000', liability_total: '110', net_assets: '890', status: 'book_estimate',
  rows: [{ account: 'a'.repeat(32), label: '美元账户', currency: 'USD', outstanding_principal: '100',
    accrued_interest: '10', liability_balance: '110', history_event_id: 'h'.repeat(32),
    liability_event_ids: ['b'.repeat(32), 'i'.repeat(32)], issue: null,
    converted_liability: { amount: '110', rate: '1', status: 'exact', observation_ids: [], context_ids: [], issue: null } }] };

test('current report shows source-bound net assets and opens the exact account', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host), opened = [];
  await act(async () => root.render(createElement(LiabilityOverview, { report: known,
    onOpenPortfolio: id => opened.push(id) })));
  for (const value of ['范围净资产估算', '890', '资产', '负债', '美元账户', '未偿本金',
    '应计利息', '零负债起点', known.rows[0].history_event_id, known.rows[0].liability_event_ids[0]])
    assert.ok(host.textContent.includes(value), value);
  await act(async () => host.querySelector('button[aria-label="查看美元账户负债事实与现金核对"]').click());
  assert.deepEqual(opened, [known.rows[0].account]);
  const field=label=>[...host.querySelectorAll('dt')].find(e=>e.textContent===label)?.nextElementSibling?.textContent;
  assert.equal(field('资产'),'1000');assert.equal(field('负债'),'110');assert.equal(field('未偿本金'),'100');assert.equal(field('应计利息'),'10');
  await act(async () => root.unmount()); host.remove();
});

test('missing baseline or FX keeps net assets Unknown rather than silently using zero', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const report = { ...known, liability_total: null, net_assets: null, status: 'partial_unknown',
    rows: [{ ...known.rows[0], outstanding_principal: null, accrued_interest: null, liability_balance: null,
      converted_liability: null, history_event_id: null, liability_event_ids: [], issue: 'liability_history_missing' }] };
  await act(async () => root.render(createElement(LiabilityOverview, { report })));
  assert.match(host.textContent, /范围净资产估算 未知/);
  assert.match(host.textContent, /零负债历史起点/);
  assert.doesNotMatch(host.textContent, /负债 0 USD/);
  await act(async () => root.render(createElement(LiabilityOverview, { report: { ...report, rows: [{ ...known.rows[0],
    converted_liability: { ...known.rows[0].converted_liability, amount: null }, issue: 'liability_fx_missing_or_invalid' }] } })));
  assert.match(host.textContent, /缺少可用汇率/);
  assert.match(host.textContent, /范围净资产估算 未知/);
  await act(async () => root.unmount()); host.remove();
});
