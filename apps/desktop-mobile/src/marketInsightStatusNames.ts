import type { MarketInsight } from "./MarketInsightPanel";
export const marketInsightStatusNames:Record<MarketInsight['status'],string>={observing:'观察中',verifying:'验证中',strengthened:'增强',weakened:'削弱',invalid:'失效'};
