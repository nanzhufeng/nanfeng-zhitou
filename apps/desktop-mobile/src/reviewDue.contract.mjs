import assert from 'node:assert/strict';
import { test } from 'node:test';
import { collectDueReviewActions } from './reviewDue.ts';

const review = (id, root, version, actions) => ({
  id, root, version, created_ms: version,
  draft: { body: { title: `Review ${root}`, actions } },
});
const action = (id, due_ms, state = 'planned') => ({ id, text: `Follow up ${id}`, due_ms, state, outcome: '' });

test('due review inbox uses only the latest frozen revision of each review root', () => {
  const history = [
    review('old-a', 'a', 1, [action('done', 90), action('kept', 95)]),
    review('new-a', 'a', 2, [action('done', 90, 'completed'), action('kept', 95)]),
    review('one-b', 'b', 1, [action('future', 101), action('due', 100)]),
  ];
  assert.deepEqual(collectDueReviewActions(history, 100).map(row => [row.reviewId, row.actionId]), [
    ['new-a', 'kept'], ['one-b', 'due'],
  ]);
});
