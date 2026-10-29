import assert from 'node:assert/strict';
import { test } from 'node:test';
import { collectDueDecisions } from './decisionDue.ts';

const decision = (id, root, version, due, stage = 'decision') => ({
  id, root, version, created_ms: 1,
  draft: { body: { title: `Decision ${id}`, stage, validation_ms: due } },
});

test('due plans and decisions use only the latest frozen version without turning plans into execution', () => {
  const history = [
    decision('old-a', 'a', 1, 80), decision('new-a', 'a', 2, 120),
    decision('due-b', 'b', 1, 100), decision('plan-c', 'c', 1, 90, 'plan'),
    decision('invalid-d', 'd', 1, Number.NaN),
  ];
  assert.deepEqual(collectDueDecisions(history, 100).map(row => [row.id, row.stage]), [
    ['plan-c', 'plan'], ['due-b', 'decision'],
  ]);
});
