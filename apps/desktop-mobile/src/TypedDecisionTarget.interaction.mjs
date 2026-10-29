import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLSelectElement', 'Event', 'MouseEvent', 'Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { TypedDecisionPanel } = await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('an exact decision handoff reads and reopens the frozen version without replacing a draft', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const saved = {
    id: 'decision-1', root: 'decision-root', version: 1, created_ms: 1000, author: 'synthetic',
    draft: { account: 'account-1', decision_ms: null, body: {
      title: 'Exact saved decision', stage: 'decision', action: 'sell', currency: 'USD',
      validation_ms: 2000, confidence: 50,
    } },
    sources: { financial: { query: { at_ms: 1000, known_ms: 1000, market_offset: 0,
      market_max_age: 86400000, fx_max_age: 86400000 }, rows: [] },
      listing: { venue: 'XNAS', currency: 'USD', revision: 1, timezone: 'America/New_York' },
      position: null, trades: [], research: [], valuations: [], fingerprint: 'fixture' },
  };
  const link = { saved: { id: 'link-1', created_ms: 1000, preview: { draft: {
    decision_id: saved.id, kind: { kind: 'attach', trade_ids: ['trade-1'] },
    reason: 'Synthetic association', retrospective: false, purchase_tranche: null,
  } } }, withdrawn: false, original: null, current: null, issues: [],
    trades: [{ source: { trade: { id: 'trade-1' }, proof: 'Synthetic source' }, financially_active: true }],
  };
  let reads = 0;
  const openedTrades = [];
  const request = async operation => {
    assert.deepEqual(operation, { action: 'typed_decision_view' }); reads++;
    return { accounts: [], typed_decision_view: { decisions: [saved], links: [link], summaries: [], coverage: [] } };
  };
  const render = async targetRevision => act(async () => root.render(createElement(TypedDecisionPanel, {
    readonly: true, securities: [], request, journal: true, targetId: saved.id, targetRevision,
    onOpenTrade: target => openedTrades.push(target),
  })));
  await render(1);
  const exact = host.querySelector('[aria-label="决定版本 decision-1"]');
  assert.equal(exact?.open, true);
  assert.match(exact.textContent, /Exact saved decision/);
  await act(async () => host.querySelector('button[aria-label="打开原成交 trade-1"]').click());
  assert.deepEqual(openedTrades, [{ accountId: 'account-1', tradeId: 'trade-1' }]);
  exact.open = false;
  await render(2);
  assert.equal(exact.open, true, 'selecting the same due decision again must reopen it');
  assert.equal(reads, 2);
  await act(async () => root.unmount()); host.remove();
});
