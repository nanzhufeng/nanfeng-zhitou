type Account = { id: string; currency: string; label?: string; opening?: string; opening_ms?: number; evidence?: string };
type Security = { listing: string; instrument: string; catalog: string; currency: string };
type Trade = {
  id: string; listing?: string; instrument: string; catalog?: string; currency?: string;
  side: string; quantity: string; execution_price: string; fee: string; tax: string;
  trade_ms: number; settlement_ms: number; reverses: string | null;
};
type Candidate = {
  token?: unknown;
  input?: Record<string, unknown> | null;
  result?: { account?: Account | null; trades?: Trade[]; securities?: Security[] } | null;
} | null | undefined;

const inputFields: Record<string, readonly string[]> = {
  account: ['kind', 'label', 'opening', 'opening_ms', 'evidence'],
  cash: ['kind', 'account', 'amount', 'effective_ms', 'order', 'evidence'],
  trade: ['kind', 'account', 'side', 'quantity', 'price', 'fee', 'tax', 'trade_ms', 'settlement_ms', 'evidence'],
  reverse_cash: ['kind', 'account', 'target', 'evidence'],
  reverse_trade: ['kind', 'account', 'target', 'evidence'],
};
const decimalFields = new Set(['opening', 'amount', 'quantity', 'price', 'fee', 'tax']);

function decimalText(value: unknown): string | null {
  if (typeof value !== 'string' || !/^-?\d+(?:\.\d+)?$/.test(value)) return null;
  const negative = value.startsWith('-');
  const [integer, fraction = ''] = (negative ? value.slice(1) : value).split('.');
  const decimal = fraction.replace(/0+$/, '');
  const normalized = integer.replace(/^0+(?=\d)/, '') + (decimal ? `.${decimal}` : '');
  return normalized === '0' ? '0' : `${negative ? '-' : ''}${normalized}`;
}

function sameInput(request: Record<string, unknown>, returned: Record<string, unknown>): boolean {
  const fields = typeof request.kind === 'string' ? inputFields[request.kind] : undefined;
  if (!fields || Object.keys(request).length !== fields.length || Object.keys(returned).length !== fields.length) return false;
  return fields.every(field => Object.hasOwn(request, field) && Object.hasOwn(returned, field)
    && (decimalFields.has(field)
      ? decimalText(request[field]) !== null && decimalText(request[field]) === decimalText(returned[field])
      : request[field] === returned[field]));
}

function sameTradeResult(request: Record<string, unknown>, candidate: NonNullable<Candidate>, listing: string | null | undefined, securities: readonly Security[]): boolean {
  if (!listing || !candidate.result || !Array.isArray(candidate.result.trades) || !Array.isArray(candidate.result.securities)) return false;
  const known = securities.filter(security => security.listing === listing);
  const returned = candidate.result.securities.filter(security => security.listing === listing);
  const projected = candidate.result.trades.filter(trade => trade.id === candidate.token);
  if (known.length !== 1 || returned.length !== 1 || projected.length !== 1) return false;
  const expected = known[0];
  const mapped = returned[0];
  const trade = projected[0];
  if (!expected || !mapped || !trade || !candidate.result.account) return false;
  return expected.currency === candidate.result.account.currency
    && mapped.instrument === expected.instrument && mapped.catalog === expected.catalog && mapped.currency === expected.currency
    && trade.listing === listing && trade.instrument === expected.instrument && trade.catalog === expected.catalog
    && trade.currency === expected.currency && trade.reverses === null && trade.side === request.side
    && decimalText(request.quantity) !== null && decimalText(trade.quantity) === decimalText(request.quantity)
    && decimalText(request.price) !== null && decimalText(trade.execution_price) === decimalText(request.price)
    && decimalText(request.fee) !== null && decimalText(trade.fee) === decimalText(request.fee)
    && decimalText(request.tax) !== null && decimalText(trade.tax) === decimalText(request.tax)
    && trade.trade_ms === request.trade_ms && trade.settlement_ms === request.settlement_ms;
}

export function ledgerPreviewAccountError(
  requestInput: Record<string, unknown>,
  candidate: Candidate,
  accounts: readonly Account[],
  listing?: string | null,
  securities: readonly Security[] = [],
  requestedCurrency?: string,
): string | null {
  const mismatch = '账务预览回包与本次账户、原币或事件类型不一致；已保留草稿，请重新生成预览。';
  if (!candidate || typeof candidate.token !== 'string' || !candidate.token.trim()
    || !candidate.input || !candidate.result?.account
    || !sameInput(requestInput, candidate.input)) return mismatch;
  if (requestInput.kind === 'account') {
    const account = candidate.result.account;
    // Native allocates the account ID from this preview token and trims only
    // the name. The selected currency is outside Input and must be bound here.
    return typeof requestedCurrency === 'string' && requestedCurrency.length > 0
      && account.currency === requestedCurrency && account.id === candidate.token
      && !accounts.some(existing => existing.id === account.id)
      && typeof requestInput.label === 'string' && account.label === requestInput.label.trim()
      && decimalText(requestInput.opening) !== null && decimalText(account.opening) === decimalText(requestInput.opening)
      && account.opening_ms === requestInput.opening_ms && account.evidence === requestInput.evidence
      ? null : mismatch;
  }
  const accountId = requestInput.account;
  const expected = typeof accountId === 'string' ? accounts.find(account => account.id === accountId) : undefined;
  if (!expected || candidate.input.account !== accountId || candidate.result.account.id !== accountId
    || candidate.result.account.currency !== expected.currency) return mismatch;
  if (requestInput.kind === 'trade' && !sameTradeResult(requestInput, candidate, listing, securities)) return mismatch;
  return null;
}
