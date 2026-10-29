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
const { ReviewExecutionSources } = await server.ssrLoadModule('/src/ReviewExecutionSources.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('frozen review opens only its exact cited decision version', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const body = { title: 'Original decision', stage: 'decision', action: 'sell', currency: 'USD',
    validation_ms: 100, confidence: 50 };
  const decision = { id: 'decision-1', root: 'decision-root', version: 1, created_ms: 1,
    draft: { account: 'account-1', catalog: 'catalog-1', instrument: 'stock-1', body,
      snapshot_policy: { market_offset: 0, market_max_age: 0, fx_max_age: 0 } },
    sources: { financial: { query: { at_ms: 1, known_ms: 1, market_offset: 0,
      market_max_age: 0, fx_max_age: 0 }, rows: [] },
      listing: { id: 'listing-1', venue: 'XNAS', currency: 'USD', revision: 1, timezone: 'America/New_York' },
      position: null, trades: [], research: [], valuations: [], fingerprint: 'fixture' },
  };
  const snapshot = { algorithm: 'decision-execution-review-v3',
    prefix: { decisions: 1, links: 0, trades: 0, known_ms: 1 }, decision, links: [],
    execution: { decision_id: decision.id, current: null, issues: [] }, coverage: null,
    from_ms: 1, to_ms: 100, account_in_scope: true, decision_recorded_after_period: false,
    period_execution: null, period_trade_ids: [], outside_period_trade_ids: [], issues: [],
  };
  const opened = [];
  await act(async () => root.render(createElement(ReviewExecutionSources, {
    snapshots: [snapshot], onOpenDecision: id => opened.push(id),
  })));
  await act(async () => host.querySelector('button[aria-label="打开原决定版本 decision-1"]').click());
  assert.deepEqual(opened, ['decision-1']);
  await act(async () => root.unmount()); host.remove();
});
