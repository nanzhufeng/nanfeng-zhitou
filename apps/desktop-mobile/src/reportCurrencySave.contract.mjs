import assert from 'node:assert/strict';
import { test } from 'node:test';
import { saveReportCurrencyPreference, validateReportCurrencyReceipt } from './reportCurrencySave.ts';

const previous = { revision: 4, feature_review: {}, report_currency: null };

test('report currency accepts only a newer explicit receipt for the chosen currency', async () => {
  const valid = { ...previous, revision: 5, report_currency: 'CNY' };
  assert.strictEqual(await saveReportCurrencyPreference(async () => valid, previous, 'CNY'), valid);
  for (const invalid of [
    { ...valid, report_currency: 'USD' },
    { ...valid, revision: previous.revision },
    { ...valid, revision: undefined },
    { revision: 5, feature_review: {} },
  ]) await assert.rejects(
    () => saveReportCurrencyPreference(async () => invalid, previous, 'CNY'),
    /报告币设置回执与本次选择不一致/,
  );
  assert.equal(validateReportCurrencyReceipt({ ...valid, report_currency: null }, 4, null).report_currency, null);
  assert.throws(() => validateReportCurrencyReceipt({ revision: 5, feature_review: {} }, 4, null), /回执与本次选择不一致/);
});

test('report currency preserves a transport failure', async () => {
  await assert.rejects(
    () => saveReportCurrencyPreference(async () => { throw new Error('写入回包中断'); }, previous, 'CNY'),
    /写入回包中断/,
  );
});
