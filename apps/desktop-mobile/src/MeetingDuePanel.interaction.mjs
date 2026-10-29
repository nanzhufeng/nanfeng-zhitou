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
const { MeetingDuePanel } = await server.ssrLoadModule('/src/MeetingDuePanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('alert center reads actual meeting plan periods and hands off the exact candidate', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const opened = [];
  const handled = [];
  let handling = [];
  const plans = [{ id: 'plan-1', draft: { label: 'Monthly review' } }];
  const plan_states = [{ plan_id: 'plan-1', status: 'active' }];
  const request = async operation => {
    if (operation.action === 'meeting_alert_view') return { meeting_alert_handling: handling };
    if (operation.action === 'meeting_alert_handle') {
      handled.push(operation);
      handling = [...handling, { id: `handling-${handling.length}`, plan_id: operation.plan_id,
        candidate_id: operation.candidate_id, choice: operation.choice,
        handled_ms: Date.now(), snoozed_until_ms: operation.snoozed_until_ms, reason: operation.reason }];
      return { meeting_alert_handling: handling };
    }
    assert.equal(operation.action, 'meeting_view');
    return { meeting_view: { now_ms: 100, plans, plan_states, archives: [], cancellations: [],
      selection: operation.plan_id === null ? null : { plan_id: 'plan-1', start: 0, due: 1, next: null,
        candidates: [{ id: 'candidate-1', period: { index: 0, label: '2026-08', due_ms: 80 },
          status: 'due', archive_id: null, backfilled: true }] },
    } };
  };
  await act(async () => root.render(createElement(MeetingDuePanel, {
    request, onOpenCandidate: item => opened.push(item),
  })));
  assert.match(host.textContent, /Monthly review.*2026-08/);
  assert.match(host.textContent, /历史补列/);
  await act(async () => host.querySelector('button[aria-label="打开会议候选 candidate-1"]').click());
  assert.deepEqual(opened.map(item => [item.id, item.planId, item.index]), [['candidate-1', 'plan-1', 0]]);
  await act(async () => host.querySelector('button[aria-label="确认会议提醒 plan-1:candidate-1"]').click());
  assert.deepEqual([handled[0].plan_id, handled[0].candidate_id, handled[0].index, handled[0].choice],
    ['plan-1', 'candidate-1', 0, 'acknowledge']);
  assert.match(host.textContent, /已确认/);
  await act(async () => root.unmount()); host.remove();
  const reopened = document.createElement('div'); document.body.append(reopened);
  const root2 = createRoot(reopened);
  await act(async () => root2.render(createElement(MeetingDuePanel, { request, onOpenCandidate: item => opened.push(item) })));
  assert.match(reopened.textContent, /已确认/);
  await act(async () => root2.render(createElement(MeetingDuePanel, { request, readonly: true, onOpenCandidate: item => opened.push(item) })));
  assert.equal(reopened.querySelector('button[aria-label="延后会议提醒 plan-1:candidate-1"]').disabled, true);
  await act(async () => root2.unmount()); reopened.remove();
});

test('lost meeting handling reply keeps the due item locked until history is reread', async () => {
  let writes = 0;
  let handling = [];
  const plans = [{ id: 'plan-uncertain', draft: { label: 'Monthly review' } }];
  const plan_states = [{ plan_id: 'plan-uncertain', status: 'active' }];
  const request = async operation => {
    if (operation.action === 'meeting_view') return { meeting_view: {
      now_ms: 100, plans, plan_states, archives: [], cancellations: [],
      selection: operation.plan_id === null ? null : { plan_id: 'plan-uncertain', start: 0, due: 1,
        next: null, candidates: [{ id: 'candidate-uncertain', period: { index: 0, label: '2026-08', due_ms: 80 },
          status: 'due', archive_id: null, backfilled: true }] },
    } };
    if (operation.action === 'meeting_alert_view') return { meeting_alert_handling: handling };
    assert.equal(operation.action, 'meeting_alert_handle');
    writes++;
    handling = [{ id: 'saved', plan_id: 'plan-uncertain', candidate_id: 'candidate-uncertain',
      choice: 'acknowledge', handled_ms: Date.now(), snoozed_until_ms: null, reason: '' }];
    throw new Error('reply lost after commit');
  };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => root.render(createElement(MeetingDuePanel, { request, onOpenCandidate() {} })));
    const button = () => host.querySelector('button[aria-label="确认会议提醒 plan-uncertain:candidate-uncertain"]');
    await act(async () => button().click());
    assert.match(host.textContent, /结果尚未确定/);
    assert.equal(button().disabled, true, 'a lost receipt must not allow a blind second write');
    assert.equal(writes, 1);
    await act(async () => host.querySelector('section[aria-label="月季会议到期"] > button').click());
    assert.match(host.textContent, /已确认/);
    assert.equal(writes, 1);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
