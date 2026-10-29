// Bind the immutable account to its existing ordinary-data partition. Display
// names can change; records and their original paths must not move with them.
export const ordinaryAccountBindingsKey = 'nanfeng.ordinary-account-bindings.v1';
type Account = { authority: string; user_id: string; username: string };
type Binding = { owner: string; namespace: string };
export function bindOrdinaryAccount(storage: Pick<Storage, 'getItem' | 'setItem'>, account: Account): string {
  if (![account.authority, account.user_id].every(v => /^[0-9a-f]{32}$/.test(v))) throw Error('账号资料无法核实，请重新登录。');
  const owner = `${account.authority}:${account.user_id}`;
  const raw = storage.getItem(ordinaryAccountBindingsKey);
  if (raw !== null && raw.length > 131072) throw Error('本机账号索引无法读取，请重试。');
  const value = raw === null ? { version: 1, bindings: [] } : JSON.parse(raw);
  const bindings: Binding[] = value?.bindings;
  if (value?.version !== 1 || Object.keys(value).sort().join(',') !== 'bindings,version' || !Array.isArray(bindings)
    || bindings.length > 256 || bindings.some(row => !row || Object.keys(row).sort().join(',') !== 'namespace,owner'
      || typeof row.owner !== 'string' || !/^[0-9a-f]{32}:[0-9a-f]{32}$/.test(row.owner)
      || typeof row.namespace !== 'string' || !row.namespace.startsWith('account:') || row.namespace.length > 128 || row.namespace.includes('\0'))
    || new Set(bindings.map(row => row.owner)).size !== bindings.length
    || new Set(bindings.map(row => row.namespace)).size !== bindings.length) throw Error('本机账号索引无法读取，请重试。');
  const prior = bindings.find(row => row.owner === owner);
  if (prior) return prior.namespace;
  const namespace = `account:${account.username}`;
  if (!account.username.trim() || namespace.length > 128 || namespace.includes('\0')) throw Error('账号资料无法核实，请重新登录。');
  // Ambiguous legacy ownership must never merge two accounts or expose a
  // freshly empty replacement. Keep the original bytes for explicit recovery.
  if (bindings.some(row => row.namespace === namespace)) throw Error('同名账号的资料归属待核对，请切回原账号。');
  if (bindings.length === 256) throw Error('本机账号索引已满，请先备份资料。');
  const next = JSON.stringify({ version: 1, bindings: [...bindings, { owner, namespace }] });
  storage.setItem(ordinaryAccountBindingsKey, next);
  if (storage.getItem(ordinaryAccountBindingsKey) !== next) throw Error('账号索引保存未完成，请重试。');
  return namespace;
}
