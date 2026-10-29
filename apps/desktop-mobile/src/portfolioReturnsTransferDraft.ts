export type FeeTaxDraft = {
  currency: string;
  principal: string;
  fee: string;
  tax: string;
  evidence: string;
};

type TransferFlow = { id: string; amount: string; currency: string };
type PairFeeTaxDraft = {
  other: string;
  zero_fees_confirmed: boolean;
  fee_tax?: FeeTaxDraft | null;
  fee_tax_draft?: FeeTaxDraft | null;
};

function debitCurrency(
  flow: TransferFlow,
  flows: readonly TransferFlow[],
  other: string,
) {
  const counterparty = flows.find((candidate) => candidate.id === other);
  return [flow, counterparty].find(
    (candidate) => candidate?.amount.trim().startsWith("-"),
  )?.currency;
}

export function feeTaxInputCurrency(
  flow: TransferFlow,
  flows: readonly TransferFlow[],
  other: string,
) {
  return debitCurrency(flow, flows, other) ?? flow.currency;
}

export function feeTaxComplete(value: FeeTaxDraft | null | undefined) {
  return !!value && [value.currency, value.principal, value.fee, value.tax, value.evidence].every(
    (field) => field.trim() !== "",
  );
}

export function updatePairCounterparty<T extends PairFeeTaxDraft>(
  kind: T,
  flow: TransferFlow,
  flows: readonly TransferFlow[],
  other: string,
) {
  const currency = feeTaxInputCurrency(flow, flows, other);
  return {
    ...kind,
    other,
    fee_tax_draft: kind.fee_tax_draft
      ? { ...kind.fee_tax_draft, currency }
      : kind.fee_tax_draft,
  } as T;
}

export function serializePairForPreview<T extends PairFeeTaxDraft>(kind: T) {
  const { fee_tax_draft, ...rest } = kind;
  return {
    ...rest,
    fee_tax: feeTaxComplete(fee_tax_draft) ? fee_tax_draft : undefined,
  };
}
