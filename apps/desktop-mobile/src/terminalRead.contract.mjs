import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readTerminalAccount } from './terminalRead.ts';

const account = { id: 'selected-account', label: '本人账户', currency: 'CNY' };
const terminal = returned => ({ terminal: { ledger: { account: returned }, positions: [], capabilities: [] } });

test('terminal account read accepts only the exact selected identity account and currency', async () => {
  const accepted = terminal(account);
  assert.strictEqual(await readTerminalAccount(async () => accepted, account), accepted);
  for (const wrong of [
    terminal({ ...account, id: 'other-account' }),
    terminal({ ...account, currency: 'USD' }),
  ]) await assert.rejects(() => readTerminalAccount(async () => wrong, account), /账户或币种不一致/);
});

test('terminal account read rejects missing responses and preserves backend failures', async () => {
  await assert.rejects(() => readTerminalAccount(async () => ({}), account), /未返回账户结果/);
  await assert.rejects(() => readTerminalAccount(async () => { throw new Error('账户读取失败'); }, account), /账户读取失败/);
});
