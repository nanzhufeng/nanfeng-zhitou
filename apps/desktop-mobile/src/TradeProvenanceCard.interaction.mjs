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
const { TradeProvenanceCard } = await server.ssrLoadModule('/src/TradeProvenanceCard.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('exact linked trade reveals current ledger fact, verified source and reversal without rewriting the decision snapshot', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const trade = { id: 'trade-1', instrument: 'security-1', side: 'sell', quantity: '2',
    execution_price: '100', fee: '1', tax: '0', trade_ms: 100, settlement_ms: 200,
    source_version: 'v1', reverses: null };
  const snapshot = { account: { id: 'account-1', currency: 'USD' }, as_of_ms: 300,
    securities: [{ instrument: 'security-1', symbol: 'AAPL' }],
    trades: [trade, { ...trade, id: 'reversal-1', reverses: 'trade-1' }],
    trade_sources: { 'trade-1': 'statement.csv · 原始第42行 · REF-1 · SHA256 abc123 · v1' },
    trade_source_locations: { 'trade-1': { file_id: 'file-1', source_line: 42 } },
  };
  const opened = [];
  await act(async () => root.render(createElement(TradeProvenanceCard, {
    snapshot, accountId: 'account-1', tradeId: 'trade-1', onOpenSource: (...args) => opened.push(args),
  })));
  assert.match(host.textContent, /AAPL.*数量 2.*100 USD/s);
  assert.match(host.textContent, /statement\.csv.*原始第42行.*SHA256 abc123/s);
  assert.match(host.textContent, /已冲正，原成交保留/);
  await act(async () => host.querySelector('button').click());
  assert.deepEqual(opened, [['file-1', 42]]);
  await act(async () => root.render(createElement(TradeProvenanceCard, {
    snapshot, accountId: 'other-account', tradeId: 'trade-1',
  })));
  assert.doesNotMatch(host.textContent, /statement\.csv/);
  assert.match(host.textContent, /账户不一致/);
  assert.equal(host.querySelector('button'), null);
  await act(async () => root.unmount()); host.remove();
});
