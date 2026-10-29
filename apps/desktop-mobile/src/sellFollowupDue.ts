import type { SellFollowupView } from './SellFollowupPanel';

export type DueSellFollowup = {
  id: string;
  planId: string;
  months: number;
  localDate: string;
  dueMs: number;
  anchorActive: boolean;
};

export function collectDueSellFollowups(view: SellFollowupView): DueSellFollowup[] {
  const activePlans = new Set(view.plan_states.filter(state => state.status === 'active').map(state => state.plan_id));
  return view.candidates
    .filter(candidate => activePlans.has(candidate.plan_id) && candidate.status === 'due' &&
      candidate.report_id === null && candidate.due.due_ms <= view.now_ms)
    .map(candidate => ({ id: candidate.id, planId: candidate.plan_id,
      months: candidate.due.months, localDate: candidate.due.local_date,
      dueMs: candidate.due.due_ms, anchorActive: candidate.anchor_active }))
    .sort((a, b) => a.dueMs - b.dueMs || a.id.localeCompare(b.id));
}
