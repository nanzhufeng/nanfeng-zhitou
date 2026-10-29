import assert from 'node:assert/strict';
import { test } from 'node:test';
import { collectDueSellFollowups } from './sellFollowupDue.ts';

test('sell reminders use only unreported due candidates of active plans and preserve broken-anchor warning', () => {
  const candidate = (id, planId, months, dueMs, status = 'due', reportId = null, anchorActive = true) => ({
    id, plan_id: planId, due: { months, due_ms: dueMs, local_date: '2026-09-25' },
    status, report_id: reportId, anchor_active: anchorActive,
  });
  const view = {
    now_ms: 100, plans: [], reports: [], cancellations: [],
    plan_states: [
      { plan_id: 'active', status: 'active' },
      { plan_id: 'old', status: 'superseded' },
      { plan_id: 'cancelled', status: 'cancelled' },
    ],
    candidates: [
      candidate('later', 'active', 3, 120, 'pending'),
      candidate('due-3', 'active', 3, 100, 'due', null, false),
      candidate('due-1', 'active', 1, 80),
      candidate('reported', 'active', 6, 70, 'confirmed', 'report-1'),
      candidate('old-due', 'old', 1, 50),
      candidate('cancelled-due', 'cancelled', 1, 40),
      candidate('inconsistent', 'active', 12, 150, 'due'),
    ],
  };
  assert.deepEqual(collectDueSellFollowups(view).map(row => row.id), ['due-1', 'due-3']);
  assert.equal(collectDueSellFollowups(view)[1].anchorActive, false);
});
