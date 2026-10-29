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
const { SellFollowupDuePanel } = await server.ssrLoadModule('/src/SellFollowupDuePanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('alert center reads sell candidates and hands off the exact due candidate', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const opened = [];
  const handled = [];
  let handling = [];
  const view = { now_ms: 100, plans: [], reports: [], cancellations: [],
    plan_states: [{ plan_id: 'plan-1', status: 'active' }],
    candidates: [{ id: 'candidate-1', plan_id: 'plan-1', due: { months: 1, due_ms: 100, local_date: '2026-09-25' }, status: 'due', report_id: null, anchor_active: false }],
  };
  const request = async operation => {
    if (operation.action === 'sell_followup_view') return { sell_followup_view: view };
    if (operation.action === 'sell_alert_view') return { sell_alert_handling: handling };
    if (operation.action === 'sell_alert_handle') {
      handled.push(operation);
      handling = [...handling, { id: `handling-${handling.length}`, candidate_id: operation.candidate_id,
        choice: operation.choice, handled_ms: Date.now(),
        snoozed_until_ms: operation.snoozed_until_ms, reason: operation.reason }];
      return { sell_alert_handling: handling };
    }
    throw new Error(`unexpected action ${operation.action}`);
  };
  await act(async () => root.render(createElement(SellFollowupDuePanel, {
    request, onOpenCandidate: id => opened.push(id),
  })));
  assert.match(host.textContent, /1 个月卖后复盘/);
  assert.match(host.textContent, /原成交关联已失效/);
  await act(async () => host.querySelector('button[aria-label="打开卖后候选 candidate-1"]').click());
  assert.deepEqual(opened, ['candidate-1']);
  await act(async () => host.querySelector('button[aria-label="确认卖后提醒 candidate-1"]').click());
  assert.equal(handled[0].choice, 'acknowledge');
  assert.match(host.textContent, /已确认/);
  await act(async () => root.unmount()); host.remove();
  const reopened = document.createElement('div'); document.body.append(reopened);
  const root2 = createRoot(reopened);
  await act(async () => root2.render(createElement(SellFollowupDuePanel, { request, onOpenCandidate: id => opened.push(id) })));
  assert.match(reopened.textContent, /已确认/);
  await act(async () => root2.render(createElement(SellFollowupDuePanel, { request, readonly: true, onOpenCandidate: id => opened.push(id) })));
  assert.equal(reopened.querySelector('button[aria-label="延后卖后提醒 candidate-1"]').disabled, true);
  await act(async () => root2.unmount()); reopened.remove();
});
