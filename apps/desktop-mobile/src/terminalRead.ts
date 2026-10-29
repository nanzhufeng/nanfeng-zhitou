import type { TerminalView } from './TerminalPanel';

export async function readTerminalAccount<T extends { terminal?: TerminalView | null }>(
  request: () => Promise<T>, account: { id: string; currency: string },
): Promise<T> {
  const response = await request();
  if (!response?.terminal) throw new Error('终端读取未返回账户结果，请重新核对');
  const actual = response.terminal.ledger?.account;
  if (actual?.id !== account.id || actual.currency !== account.currency)
    throw new Error('终端读取回包与所选账户或币种不一致，结果已隐藏');
  return response;
}
