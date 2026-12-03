import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ledgerPreviewAccountError } from './ledgerPreviewAccount.ts';

const selected = { id: 'account-a', currency: 'USD' };
const other = { id: 'account-b', currency: 'CNY' };
const cash = { kind: 'cash', account: selected.id, amount: '10', effective_ms: 1000, order: 1, evidence: 'synthetic source' };
const preview = (input, account) => ({ token: 'preview-token', input, result: { account } });

test('cash preview belongs to the selected account, currency and event kind', () => {
  assert.equal(ledgerPreviewAccountError(cash, preview(cash, selected), [selected, other]), null);
  for (const wrong of [
    preview({ ...cash, account: other.id }, other),
    preview(cash, other),
    preview(cash, { ...selected, currency: 'CNY' }),
    preview({ ...cash, kind: 'trade' }, selected),
    { ...preview(cash, selected), token: '' },
  ]) assert.match(ledgerPreviewAccountError(cash, wrong, [selected, other]) ?? '', /预览.*不一致|预览.*缺失/);
});

test('a malformed or unknown-account preview cannot enter confirmation', () => {
  assert.match(ledgerPreviewAccountError(cash, null, [selected]) ?? '', /预览.*不一致|预览.*缺失/);
  assert.match(ledgerPreviewAccountError(cash, preview(cash, selected), [other]) ?? '', /预览.*不一致|预览.*缺失/);
});

test('same-account preview must preserve the cash and trade draft semantics', () => {
  const trade = { kind: 'trade', account: selected.id, side: 'buy', quantity: '2.00', price: '15.50', fee: '0.50', tax: '0', trade_ms: 1000, settlement_ms: 2000, evidence: 'synthetic trade source' };
  const security = { listing: 'listing-a', instrument: 'instrument-a', catalog: 'catalog-a', currency: 'USD' };
  const execution = { id: 'preview-token', ...security, side: 'buy', quantity: '2', execution_price: '15.5', fee: '0.5', tax: '0', trade_ms: 1000, settlement_ms: 2000, reverses: null };
  const tradeCandidate = input => ({ ...preview(input, selected), result: { account: selected, trades: [execution], securities: [security] } });
  assert.equal(ledgerPreviewAccountError({ ...cash, amount: '10.00' }, preview(cash, selected), [selected]), null);
  assert.equal(ledgerPreviewAccountError(trade, tradeCandidate({ ...trade, quantity: '2', price: '15.5', fee: '0.5' }), [selected], security.listing, [security]), null);
  for (const wrong of [
    preview({ ...cash, amount: '900' }, selected),
    preview({ ...cash, effective_ms: 2000 }, selected),
    preview({ ...cash, evidence: 'unrelated cash source' }, selected),
  ]) assert.match(ledgerPreviewAccountError(cash, wrong, [selected]) ?? '', /预览.*不一致/);
  for (const wrong of [
    tradeCandidate({ ...trade, side: 'sell' }),
    tradeCandidate({ ...trade, quantity: '3' }),
    tradeCandidate({ ...trade, price: '25.5' }),
    tradeCandidate({ ...trade, fee: '5.5' }),
    tradeCandidate({ ...trade, tax: '5' }),
    tradeCandidate({ ...trade, settlement_ms: 3000 }),
    tradeCandidate({ ...trade, evidence: 'unrelated trade source' }),
  ]) assert.match(ledgerPreviewAccountError(trade, wrong, [selected], security.listing, [security]) ?? '', /预览.*不一致/);
});

test('new account preview can carry its newly allocated account id', () => {
  const opening = { kind: 'account', label: '新账户', opening: '100', opening_ms: 1000, evidence: 'synthetic opening' };
  const account = { id: 'preview-token', currency: 'USD', label: opening.label, opening: opening.opening, opening_ms: opening.opening_ms, evidence: opening.evidence };
  assert.equal(ledgerPreviewAccountError(opening, preview(opening, account), [], null, [], 'USD'), null);
  assert.equal(ledgerPreviewAccountError({ ...opening, opening: '100.00' }, preview(opening, account), [], null, [], 'USD'), null);
  assert.match(ledgerPreviewAccountError(opening, preview({ ...opening, label: '其他账户' }, account), [], null, [], 'USD') ?? '', /预览.*不一致/);
});

test('a reversal preview retains its exact target and source', () => {
  const reversal = { kind: 'reverse_cash', account: selected.id, target: 'cash-event-1', evidence: 'synthetic correction source' };
  assert.equal(ledgerPreviewAccountError(reversal, preview(reversal, selected), [selected]), null);
  assert.match(ledgerPreviewAccountError(reversal, preview({ ...reversal, target: 'cash-event-2' }, selected), [selected]) ?? '', /预览.*不一致/);
  assert.match(ledgerPreviewAccountError(reversal, preview({ ...reversal, evidence: 'other source' }, selected), [selected]) ?? '', /预览.*不一致/);
});

test('trade preview must bind the selected listing and projected execution to this token', () => {
  const trade = { kind: 'trade', account: selected.id, side: 'buy', quantity: '2', price: '15.5', fee: '0.5', tax: '0', trade_ms: 1000, settlement_ms: 2000, evidence: 'synthetic trade source' };
  const securities = [
    { listing: 'listing-a', instrument: 'instrument-a', catalog: 'catalog-a', currency: 'USD' },
    { listing: 'listing-b', instrument: 'instrument-b', catalog: 'catalog-b', currency: 'USD' },
  ];
  const execution = { id: 'preview-token', listing: 'listing-a', instrument: 'instrument-a', catalog: 'catalog-a', currency: 'USD', side: 'buy', quantity: '2', execution_price: '15.5', fee: '0.5', tax: '0', trade_ms: 1000, settlement_ms: 2000, reverses: null };
  const candidate = projected => ({ ...preview(trade, selected), result: { account: selected, trades: projected, securities } });
  assert.equal(ledgerPreviewAccountError(trade, candidate([execution]), [selected], 'listing-a', securities), null);
  for (const wrong of [
    candidate([{ ...execution, listing: 'listing-b', instrument: 'instrument-b', catalog: 'catalog-b' }]),
    candidate([{ ...execution, instrument: 'instrument-b' }]),
    candidate([{ ...execution, side: 'sell' }]),
    candidate([{ ...execution, quantity: '3' }]),
    candidate([{ ...execution, execution_price: '25.5' }]),
    candidate([{ ...execution, fee: '5.5' }]),
    candidate([{ ...execution, tax: '5' }]),
    candidate([{ ...execution, settlement_ms: 3000 }]),
    candidate([{ ...execution, id: 'other-token' }]),
    candidate([execution, execution]),
  ]) assert.match(ledgerPreviewAccountError(trade, wrong, [selected], 'listing-a', securities) ?? '', /预览.*不一致/);
});
