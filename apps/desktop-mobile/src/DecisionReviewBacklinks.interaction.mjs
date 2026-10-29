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
const { DecisionReviewBacklinks } = await server.ssrLoadModule('/src/DecisionReviewBacklinks.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('a frozen decision finds only reviews citing its exact version and opens the selected version', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const opened = [];
  const reviews = [
    { id: 'review-old', root: 'review-root', version: 1, draft: { decision_ids: ['decision-a'], body: { title: 'Original review' } } },
    { id: 'review-new', root: 'review-root', version: 2, draft: { decision_ids: ['decision-a'], body: { title: 'Corrected review' } } },
    { id: 'review-other', root: 'other-root', version: 1, draft: { decision_ids: ['decision-b'], body: { title: 'Other review' } } },
  ];
  const request = async operation => {
    assert.deepEqual(operation, { action: 'investment_review_view' });
    return { investment_review_view: { history: reviews, returns: [] } };
  };
  await act(async () => root.render(createElement(DecisionReviewBacklinks, {
    decisions: [{ id: 'decision-a', draft: { body: { title: 'Buy decision' } }, version: 1 }],
    request, onOpenReview: id => opened.push(id),
  })));
  await act(async () => host.querySelector('button').click());
  assert.match(host.textContent, /Original review.*历史版本.*Corrected review.*当前版本/s);
  assert.doesNotMatch(host.textContent, /Other review/);
  await act(async () => host.querySelector('button[aria-label="打开复盘版本 review-old"]').click());
  assert.deepEqual(opened, ['review-old']);
  await act(async () => root.unmount()); host.remove();
});
