import type { MeetingView } from './MeetingCalendarPanel';
import type { LedgerResponse } from './Ledger';

export type DueMeeting = {
  id: string;
  planId: string;
  planLabel: string;
  index: number;
  periodLabel: string;
  dueMs: number;
  backfilled: boolean;
};

export function collectDueMeetings(view: MeetingView): DueMeeting[] {
  const selection = view.selection;
  if (!selection || !view.plan_states.some(state => state.plan_id === selection.plan_id && state.status === 'active')) return [];
  const plan = view.plans.find(item => item.id === selection.plan_id);
  if (!plan) return [];
  return selection.candidates
    .filter(candidate => candidate.status === 'due' && candidate.archive_id === null &&
      candidate.period.due_ms <= view.now_ms)
    .map(candidate => ({ id: candidate.id, planId: plan.id, planLabel: plan.draft.label,
      index: candidate.period.index, periodLabel: candidate.period.label,
      dueMs: candidate.period.due_ms, backfilled: candidate.backfilled }));
}

export async function readDueMeetings(request: (operation: Record<string, unknown>) => Promise<LedgerResponse>): Promise<DueMeeting[]> {
  const read = async (planId: string | null, start: number | null): Promise<MeetingView> => {
    const response = await request({ action: 'meeting_view', plan_id: planId, start });
    if (!response.meeting_view) throw new Error('会议日历未返回，无法判断到期期间。');
    return response.meeting_view;
  };
  const inventory = await read(null, null);
  const rows: DueMeeting[] = [];
  for (const state of inventory.plan_states.filter(item => item.status === 'active')) {
    let start = 0;
    while (true) {
      const view = await read(state.plan_id, start);
      const selection = view.selection;
      if (!selection || selection.plan_id !== state.plan_id) throw new Error('会议日历返回了不匹配的计划。');
      rows.push(...collectDueMeetings(view));
      const next = selection.next;
      if (next === null || next >= selection.due) break;
      if (!Number.isSafeInteger(next) || next <= start) throw new Error('会议日历分页未前进，已停止读取。');
      start = next;
    }
  }
  return rows.sort((a, b) => a.dueMs - b.dueMs || a.id.localeCompare(b.id));
}
