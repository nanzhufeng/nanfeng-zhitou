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
const { SellFollowupPanel } = await server.ssrLoadModule('/src/SellFollowupPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('an exact sell follow-up handoff rereads and reopens its original plan without writing a report', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const due = { months: 1, local_date: '2026-09-25', due_ms: 100 };
  const plan = { id: 'plan-1', algorithm: 'calendar', created_ms: 1,
    draft: { decision_id: 'decision-1', trade_id: 'trade-1', body: {
      reason: 'position_control', extent: 'partial', rationale: 'Synthetic fixture',
      known_information: 'Synthetic information', after_sale_plan: 'Review later', offset_minutes: 480,
    } }, dues: [due], source: { decision: { draft: { body: {
      title: 'Sell decision', stage: 'decision', action: 'sell', currency: 'USD',
      validation_ms: 100, confidence: 50,
    } } }, prefix: { known_ms: 1, decisions: 1, links: 1, trades: 1 }, links: [] },
  };
  const view = { now_ms: 100, plans: [plan], reports: [], cancellations: [],
    plan_states: [{ plan_id: 'plan-1', root: 'plan-1', head: 'plan-1', version: 1, status: 'active' }],
    candidates: [{ id: 'candidate-1', plan_id: 'plan-1', due, status: 'due', anchor_active: true, report_id: null }],
  };
  let reads = 0;
  const request = async operation => {
    assert.deepEqual(operation, { action: 'sell_followup_view' }); reads++;
    return { sell_followup_view: view };
  };
  const render = async targetRevision => act(async () => root.render(createElement(SellFollowupPanel, {
    readonly: true, request, targetCandidateId: 'candidate-1', targetRevision,
  })));
  await render(1);
  const panel = host.querySelector('details[aria-label="卖出后复盘跟踪"]');
  const original = host.querySelector('details[aria-label="卖后计划 plan-1"]');
  assert.equal(panel?.open, true);
  assert.equal(original?.open, true);
  assert.match(original.textContent, /候选 candidate-1/);
  original.open = false;
  await render(2);
  assert.equal(original.open, true, 'repeat handoff reopens the exact plan');
  assert.equal(reads, 2);
  await act(async () => root.unmount()); host.remove();
});
