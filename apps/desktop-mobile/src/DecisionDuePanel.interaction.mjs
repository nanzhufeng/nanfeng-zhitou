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
const { DecisionDuePanel } = await server.ssrLoadModule('/src/DecisionDuePanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('alert center reads real frozen decisions and opens only the due current decision version', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const opened = [];
  const handled = [];
  let handling = [];
  const now = Date.now();
  const decision = (id, rootId, version, stage, dueMs) => ({
    id, root: rootId, version, draft: { body: { title: `Decision ${id}`, stage, validation_ms: dueMs } },
  });
  const decisions = [
    decision('superseded', 'a', 1, 'decision', now - 100),
    decision('current-future', 'a', 2, 'decision', now + 100000),
    decision('current-due', 'b', 1, 'decision', now - 100),
    decision('unconfirmed-plan', 'c', 1, 'plan', now - 100),
  ];
  const request = async operation => {
    if (operation.action === 'typed_decision_view') return { typed_decision_view: { decisions, links: [], summaries: [], coverage: [] } };
    if (operation.action === 'decision_alert_view') return { decision_alert_handling: handling };
    if (operation.action === 'decision_alert_handle') {
      handled.push(operation);
      handling = [...handling, { id: `handling-${handling.length}`, owner: 'identity-a',
        decision_id: operation.decision_id, choice: operation.choice,
        handled_ms: Date.now(), snoozed_until_ms: operation.snoozed_until_ms, reason: operation.reason }];
      return { decision_alert_handling: handling };
    }
    throw new Error(`unexpected action ${operation.action}`);
  };
  await act(async () => root.render(createElement(DecisionDuePanel, {
    request, onOpenDecision: id => opened.push(id),
  })));
  assert.match(host.textContent, /Decision current-due/);
  assert.match(host.textContent, /Decision unconfirmed-plan.*计划待核/);
  assert.doesNotMatch(host.textContent, /Decision superseded|Decision current-future/);
  await act(async () => host.querySelector('button[aria-label="打开决定版本 unconfirmed-plan"]').click());
  assert.deepEqual(opened, ['unconfirmed-plan']);
  await act(async () => host.querySelector('button[aria-label="打开决定版本 current-due"]').click());
  assert.deepEqual(opened, ['unconfirmed-plan', 'current-due']);
  await act(async () => host.querySelector('button[aria-label="确认决定提醒 current-due"]').click());
  assert.equal(handled[0].choice, 'acknowledge');
  assert.match(host.textContent, /已确认/);
  await act(async () => root.unmount()); host.remove();
  const reopened = document.createElement('div'); document.body.append(reopened);
  const root2 = createRoot(reopened);
  await act(async () => root2.render(createElement(DecisionDuePanel, { request, onOpenDecision: id => opened.push(id) })));
  assert.match(reopened.textContent, /已确认/);
  await act(async () => root2.render(createElement(DecisionDuePanel, { request, readonly: true, onOpenDecision: id => opened.push(id) })));
  assert.equal(reopened.querySelector('button[aria-label="延后决定提醒 current-due"]').disabled, true);
  await act(async () => root2.unmount()); reopened.remove();
});
