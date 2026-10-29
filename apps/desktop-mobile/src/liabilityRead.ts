export type LiabilityHistory = {
  flat_at: {
    effective_ms: string;
    order: number;
    order_domain: string;
  };
  recorded_ms: string;
  evidence: {
    source: string;
    natural_key: string;
    version: string;
    raw: number[];
  };
};

export type LiabilityKind =
  | "borrow"
  | "principal_repayment"
  | "interest_accrual"
  | "interest_payment";

export type LiabilityRecordDraft = {
  kind: LiabilityKind;
  amount: string;
  effective_ms: number;
  order: number;
  evidence: string;
};

export type LiabilityHistoryDraft = {
  effective_ms: number;
  order: number;
  evidence: string;
  target: string | null;
  reason: string | null;
};

function singleLine(value: string, message: string): string {
  const text = value.trim();
  if (!text || text.includes("\n") || text.includes("\r")) throw new Error(message);
  return text;
}

export function makeLiabilityHistoryDraft(
  localDateTime: string,
  orderText: string,
  evidenceText: string,
  confirmed: boolean,
  target: string | null,
  reasonText: string,
  now: number,
): LiabilityHistoryDraft {
  if (!confirmed) throw new Error("请先确认该时点前本账户没有负债");
  const effective = new Date(localDateTime).getTime();
  const order = Number(orderText);
  if (!Number.isSafeInteger(effective) || effective < 0 || effective > now) {
    throw new Error("零负债历史起点必须是当前时点或更早的有效本机时间");
  }
  if (!Number.isSafeInteger(order) || order < 1 || order > 4_294_967_295) {
    throw new Error("零负债历史顺序必须是 1 至 4294967295 的整数");
  }
  const evidence = singleLine(evidenceText, "请填写单行零负债历史依据");
  const reason = target
    ? singleLine(reasonText, "修订零负债历史必须填写单行理由")
    : null;
  return {effective_ms: effective, order, evidence, target, reason};
}

export function makeLiabilityHistoryWithdrawDraft(target: string, reasonText: string) {
  if (!target) throw new Error("没有可撤回的当前零负债历史声明");
  return {
    target,
    reason: singleLine(reasonText, "撤回零负债历史必须填写单行理由"),
  };
}

export function makeLiabilityCashPairDraft(
  liabilityEvent: string,
  cashRoot: string,
  evidenceText: string,
) {
  if (!liabilityEvent || !cashRoot) throw new Error("请选择负债事实和现有现金事实");
  return {
    liability_event: liabilityEvent,
    cash_root: cashRoot,
    evidence: singleLine(evidenceText, "请填写单行负债现金配对依据"),
  };
}

export function makeLiabilityCashRevokeDraft(target: string, reasonText: string) {
  if (!target) throw new Error("没有可撤回的负债现金配对");
  return {
    target,
    reason: singleLine(reasonText, "请填写单行负债现金配对撤回理由"),
  };
}

export function makeLiabilityHistory(
  account: string,
  localDateTime: string,
  evidenceText: string,
  confirmed: boolean,
  now: number,
): LiabilityHistory {
  const evidence = evidenceText.trim();
  const effective = new Date(localDateTime).getTime();
  if (!confirmed) throw new Error("请先确认该时点前本账户没有负债");
  if (!Number.isSafeInteger(effective) || effective < 0 || effective > now) {
    throw new Error("零负债历史起点必须是当前时点或更早的有效本机时间");
  }
  if (!evidence) throw new Error("请填写零负债历史起点依据");
  return {
    flat_at: {
      effective_ms: String(effective),
      order: 0,
      order_domain: "liability-history-v1",
    },
    recorded_ms: String(now),
    evidence: {
      source: "human-liability-history-v1",
      natural_key: `liability-zero-${account}-${effective}`,
      version: "1",
      raw: Array.from(new TextEncoder().encode(evidence)),
    },
  };
}

export function makeLiabilityRecordDraft(
  kind: LiabilityKind,
  amountText: string,
  localDateTime: string,
  orderText: string,
  evidenceText: string,
  now: number,
): LiabilityRecordDraft {
  const amount = amountText.trim();
  const evidence = evidenceText.trim();
  const effective = new Date(localDateTime).getTime();
  const order = Number(orderText);
  if (!amount) throw new Error("请填写负债金额");
  if (!Number.isSafeInteger(effective) || effective < 0 || effective > now) {
    throw new Error("负债业务时点必须是当前时点或更早的有效本机时间");
  }
  if (!Number.isSafeInteger(order) || order < 1 || order > 4_294_967_295) {
    throw new Error("负债业务顺序必须是 1 至 4294967295 的整数");
  }
  if (!evidence || evidence.includes("\n") || evidence.includes("\r")) {
    throw new Error("请填写单行负债来源依据");
  }
  return {kind, amount, effective_ms: effective, order, evidence};
}
