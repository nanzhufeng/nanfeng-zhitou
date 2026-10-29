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
const { ReviewDuePanel } = await server.ssrLoadModule('/src/ReviewDuePanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('alert inbox reads frozen review and opens the exact due review version', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const opened = [];
  const handled = [];
  let handling = [];
  const now = Date.now();
  const history = [
    { id: 'old', root: 'review-a', version: 1, draft: { body: { title: 'Old', actions: [{ id: 'a', text: 'Old action', due_ms: now - 10, state: 'planned' }] } } },
    { id: 'latest', root: 'review-a', version: 2, draft: { body: { title: 'Current review', actions: [
      { id: 'a', text: 'Finished action', due_ms: now - 10, state: 'completed' },
      { id: 'b', text: 'Verify filing', due_ms: now - 10, state: 'planned' },
      { id: 'c', text: 'Later action', due_ms: now + 100000, state: 'planned' },
    ] } } },
  ];
  const request = async operation => {
    if (operation.action === 'investment_review_view') return { investment_review_view: { history, returns: [] } };
    if (operation.action === 'review_alert_view') return { review_alert_handling: handling };
    if (operation.action === 'review_alert_handle') {
      handled.push(operation);
      handling = [...handling, { id: `handling-${handling.length}`, owner: 'identity-a',
        review_id: operation.review_id, action_id: operation.action_id,
        choice: operation.choice, handled_ms: Date.now(),
        snoozed_until_ms: operation.snoozed_until_ms, reason: operation.reason }];
      return { review_alert_handling: handling };
    }
    throw new Error(`unexpected action ${operation.action}`);
  };
  await act(async () => { root.render(createElement(ReviewDuePanel, { request, onOpenReview: id => opened.push(id) })); });
  assert.match(host.textContent, /Verify filing/);
  assert.doesNotMatch(host.textContent, /Old action|Finished action|Later action/);
  await act(async () => host.querySelector('button[aria-label="打开复盘 latest"]').click());
  assert.deepEqual(opened, ['latest']);
  await act(async () => host.querySelector('button[aria-label="确认提醒 latest:b"]').click());
  assert.equal(handled[0].choice, 'acknowledge');
  assert.match(host.textContent, /已确认/);
  await act(async () => root.unmount()); host.remove();
  const reopened = document.createElement('div'); document.body.append(reopened);
  const root2 = createRoot(reopened);
  await act(async () => root2.render(createElement(ReviewDuePanel, { request, onOpenReview: id => opened.push(id) })));
  assert.match(reopened.textContent, /已确认/);
  await act(async () => root2.render(createElement(ReviewDuePanel, { request, readonly: true, onOpenReview: id => opened.push(id) })));
  assert.equal(reopened.querySelector('button[aria-label="延后提醒 latest:b"]').disabled, true);
  await act(async () => root2.unmount()); reopened.remove();
});
