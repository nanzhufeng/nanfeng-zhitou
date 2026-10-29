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
const { MeetingCalendarPanel } = await server.ssrLoadModule('/src/MeetingCalendarPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('meeting handoff rereads the exact plan page and reopens the original candidate', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const plan = { id: 'plan-1', created_ms: 1, algorithm: 'calendar',
    draft: { label: 'Monthly review', scope_id: 'scope-1', currency: 'USD', reason: 'Review',
      calendar: { frequency: 'monthly', start_month: '2026-08', offset_minutes: 480 } },
    scope: { id: 'scope-1', label: 'Portfolio', confirmed_ms: 1, cash_accounts: [], groups: [] },
  };
  const period = { index: 0, label: '2026-08', calendar_start_ms: 1, from_ms: 1,
    to_ms: 50, due_ms: 60 };
  const view = { now_ms: 100, plans: [plan], archives: [], cancellations: [],
    plan_states: [{ plan_id: 'plan-1', root: 'plan-1', head: 'plan-1', version: 1, status: 'active' }],
    selection: { plan_id: 'plan-1', total: 1, due: 1, start: 0, next: null,
      candidates: [{ id: 'candidate-1', period, status: 'due', backfilled: false, archive_id: null }] },
  };
  let reads = 0;
  const request = async operation => {
    assert.deepEqual(operation, { action: 'meeting_view', plan_id: 'plan-1', start: 0 }); reads++;
    return { meeting_view: view };
  };
  const render = async targetRevision => act(async () => root.render(createElement(MeetingCalendarPanel, {
    readonly: true, securities: [], request, targetCandidateId: 'candidate-1',
    targetPlanId: 'plan-1', targetPeriodIndex: 0, targetRevision,
  })));
  await render(1);
  const panel = host.querySelector('details[aria-label="月季投资会议"]');
  const candidate = host.querySelector('details[aria-label="会议候选 candidate-1"]');
  assert.equal(panel?.open, true);
  assert.equal(candidate?.open, true);
  candidate.open = false;
  await render(2);
  assert.equal(candidate.open, true);
  assert.equal(reads, 2);
  await act(async () => root.unmount()); host.remove();
});
