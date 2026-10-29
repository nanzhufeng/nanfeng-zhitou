import type { ReviewFrozen } from './InvestmentReviewPanel';

export type DueReviewAction = {
  reviewId: string;
  reviewTitle: string;
  actionId: string;
  text: string;
  dueMs: number;
};

export function collectDueReviewActions(history: ReviewFrozen[], nowMs: number): DueReviewAction[] {
  const latest = new Map<string, ReviewFrozen>();
  for (const review of history) {
    const previous = latest.get(review.root);
    if (!previous || review.version > previous.version) latest.set(review.root, review);
  }
  return [...latest.values()].flatMap(review => review.draft.body.actions
    .filter(action => action.state === 'planned' && Number.isFinite(action.due_ms) && action.due_ms <= nowMs)
    .map(action => ({ reviewId: review.id, reviewTitle: review.draft.body.title,
      actionId: action.id, text: action.text, dueMs: action.due_ms })))
    .sort((a, b) => a.dueMs - b.dueMs || a.reviewId.localeCompare(b.reviewId) || a.actionId.localeCompare(b.actionId));
}
