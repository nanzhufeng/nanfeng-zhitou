import type { TypedDecision } from './TypedDecisionPanel';

export type DueDecision = {
  id: string;
  title: string;
  stage: 'plan' | 'decision';
  version: number;
  dueMs: number;
};

export function collectDueDecisions(history: TypedDecision[], nowMs: number): DueDecision[] {
  const latest = new Map<string, TypedDecision>();
  for (const decision of history) {
    const previous = latest.get(decision.root);
    if (!previous || decision.version > previous.version) latest.set(decision.root, decision);
  }
  return [...latest.values()]
    .filter(decision => (decision.draft.body.stage === 'plan' || decision.draft.body.stage === 'decision') &&
      Number.isFinite(decision.draft.body.validation_ms) &&
      decision.draft.body.validation_ms > 0 && decision.draft.body.validation_ms <= nowMs)
    .map(decision => ({ id: decision.id, title: decision.draft.body.title, stage: decision.draft.body.stage,
      version: decision.version, dueMs: decision.draft.body.validation_ms }))
    .sort((a, b) => a.dueMs - b.dueMs || a.id.localeCompare(b.id));
}
