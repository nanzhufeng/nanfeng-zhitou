import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { ResearchPanel } = await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('a current linked sell reaches the exact follow-up draft only after a fresh read and explicit acceptance', async () => {
  const decisionId = 'a'.repeat(32), tradeId = 'b'.repeat(32);
  const trade = { id: tradeId, owner: 'owner', account: 'account', catalog: 'catalog',
    instrument: 'stock', listing: 'listing', listing_revision: 1, currency: 'USD',
    side: 'sell', quantity: '2', execution_price: '100', fee: '0', tax: '0',
    trade_ms: 100, recorded_ms: 110, source: 'synthetic' };
  const decision = { id: decisionId, root: decisionId, version: 1, created_ms: 120, author: 'owner',
    draft: { parent: null, account: 'account', catalog: 'catalog', instrument: 'stock', decision_ms: null,
      research_ids: [], valuation_ids: [], snapshot_policy: { market_offset: 0, market_max_age: 0, fx_max_age: 0 },
      body: { title: 'Exact sell', currency: 'USD', listing: 'listing', listing_revision: 1,
        stage: 'decision', action: 'sell', planned_price: null, planned_quantity: null, planned_amount: null,
        target_weight: null, missing_values: 'fixture', reason: 'fixture', assumptions: 'fixture',
        risks: 'fixture', invalidation: 'fixture', alternatives: 'fixture', opportunity_cost: 'fixture',
        validation_ms: 200, validation_metric: 'fixture', confidence: 50, revision_reason: 'fixture' } },
    sources: { financial: { query: { at_ms: 100, known_ms: 100, market_offset: 0,
      market_max_age: 0, fx_max_age: 0 }, rows: [] },
      listing: { id: 'listing', venue: 'XNAS', currency: 'USD', revision: 1, timezone: 'America/New_York' },
      position: null, trades: [], research: [], valuations: [], fingerprint: 'fixture' } };
  const link = { saved: { id: 'link', created_ms: 130, preview: {
    draft: { decision_id: decisionId, kind: { kind: 'attach', trade_ids: [tradeId] },
      retrospective: true, reason: 'synthetic link' } } },
    withdrawn: false, trades: [{ source: { trade, proof: 'synthetic proof' }, financially_active: true }],
    original: null, current: null, issues: [] };
  let active = true;
  const calls = [];
  const request = async operation => {
    calls.push(operation.action);
    if (operation.action === 'typed_decision_view') return { accounts: [], typed_decision_view: {
      decisions: [decision], links: [link],
      summaries: [{ decision_id: decisionId, current: null,
        current_trade_ids: active ? [tradeId] : [], issues: [] }], coverage: [] } };
    if (operation.action === 'sell_followup_view') return { accounts: [], sell_followup_view: {
      now_ms: 200, plans: [], plan_states: [], cancellations: [], reports: [], candidates: [] } };
    throw Error(`unexpected write: ${operation.action}`);
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const click = async label => {
    const button = [...host.querySelectorAll('button')].find(item => item.textContent.trim() === label);
    assert.ok(button, `button exists: ${label}`);
    await act(async () => button.click());
  };
  try {
    await act(async () => root.render(h(ResearchPanel, {
      readonly: false, securities: [], request, journal: true,
    })));
    await click('读取决定与执行关联');
    await click('以此卖出建立跟踪');
    assert.match(host.querySelector('[aria-label="卖出成交进入卖后跟踪"]')?.textContent ?? '',
      new RegExp(`${decisionId}.*${tradeId}`));
    assert.equal(host.querySelector('select[aria-label="跟踪卖出决定"]')?.value, '',
      'handoff must preserve the current plan draft until accepted');
    active = false;
    await click('核对并应用此卖出成交');
    assert.equal(host.querySelector('select[aria-label="跟踪卖出决定"]')?.value, '');
    active = true;
    await click('核对并应用此卖出成交');
    assert.equal(host.querySelector('select[aria-label="跟踪卖出决定"]')?.value, decisionId);
    assert.equal(host.querySelector('select[aria-label="跟踪规范卖出"]')?.value, tradeId);
    assert.equal(calls.includes('sell_plan_prepare'), false, 'handoff must not save a plan');
  } finally { await act(async () => root.unmount()); host.remove(); }
});
