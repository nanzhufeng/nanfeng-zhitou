import assert from 'node:assert/strict';
import { test } from 'node:test';
import { collectDueMeetings, readDueMeetings } from './meetingDue.ts';

test('meeting reminders reject superseded, cancelled, future and archived periods', () => {
  const candidate = (id, index, dueMs, status = 'due', archiveId = null) => ({
    id, period: { index, label: `Period ${index}`, due_ms: dueMs },
    status, archive_id: archiveId, backfilled: index === 0,
  });
  const view = { now_ms: 100, plans: [{ id: 'active', draft: { label: 'Active meeting' } }],
    plan_states: [{ plan_id: 'active', status: 'active' }, { plan_id: 'old', status: 'superseded' }],
    selection: { plan_id: 'active', due: 4, start: 0, next: null, candidates: [
      candidate('due-1', 1, 80), candidate('archived', 0, 50, 'archived', 'archive-1'),
      candidate('future', 4, 120, 'pending'), candidate('inconsistent', 3, 130),
    ] }, archives: [], cancellations: [],
  };
  assert.deepEqual(collectDueMeetings(view).map(row => row.id), ['due-1']);
  assert.equal(collectDueMeetings(view)[0].backfilled, false);
  assert.deepEqual(collectDueMeetings({ ...view, selection: { ...view.selection, plan_id: 'old' } }), []);
});

test('meeting reminders read every due page of every active plan without duplicating archived history', async () => {
  const calls = [];
  const plans = [{ id: 'a', draft: { label: 'Monthly' } }, { id: 'b', draft: { label: 'Quarterly' } }];
  const plan_states = [{ plan_id: 'a', status: 'active' }, { plan_id: 'b', status: 'active' }];
  const candidate = (id, index) => ({ id, period: { index, label: id, due_ms: index + 1 },
    status: 'due', archive_id: null, backfilled: false });
  const view = selection => ({ now_ms: 100, plans, plan_states, archives: [], cancellations: [], selection });
  const request = async operation => {
    calls.push(operation);
    if (operation.plan_id === null) return { meeting_view: view(null) };
    if (operation.plan_id === 'a' && operation.start === 0) return { meeting_view: view({
      plan_id: 'a', due: 25, start: 0, next: 24, candidates: [candidate('a-first', 0)],
    }) };
    if (operation.plan_id === 'a' && operation.start === 24) return { meeting_view: view({
      plan_id: 'a', due: 25, start: 24, next: null, candidates: [candidate('a-last', 24)],
    }) };
    if (operation.plan_id === 'b' && operation.start === 0) return { meeting_view: view({
      plan_id: 'b', due: 1, start: 0, next: null, candidates: [candidate('b-first', 0)],
    }) };
    throw new Error(`unexpected request ${JSON.stringify(operation)}`);
  };
  assert.deepEqual((await readDueMeetings(request)).map(row => row.id), ['a-first', 'b-first', 'a-last']);
  assert.deepEqual(calls.map(row => [row.plan_id, row.start]), [
    [null, null], ['a', 0], ['a', 24], ['b', 0],
  ]);
});
