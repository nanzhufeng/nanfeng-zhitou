import assert from 'node:assert/strict';
import { test } from 'node:test';
import { savePrivacyPreference } from './privacySave.ts';

const previous = { revision: 4, feature_review: {}, hide_financial_data: false };

test('privacy save accepts only a newer receipt for the requested hidden state', async () => {
  const valid = { ...previous, revision: 5, hide_financial_data: true };
  assert.strictEqual(await savePrivacyPreference(async () => valid, previous, true), valid);
  for (const invalid of [
    { ...valid, hide_financial_data: false },
    { ...valid, revision: previous.revision },
    { ...valid, revision: undefined },
  ]) await assert.rejects(
    () => savePrivacyPreference(async () => invalid, previous, true),
    /隐私设置回执与本次选择不一致/,
  );
});

test('privacy save rejects missing receipt and preserves backend failure', async () => {
  await assert.rejects(() => savePrivacyPreference(async () => null, previous, true), /隐私设置回执与本次选择不一致/);
  await assert.rejects(() => savePrivacyPreference(async () => { throw new Error('加密设置写入失败'); }, previous, true), /加密设置写入失败/);
});
