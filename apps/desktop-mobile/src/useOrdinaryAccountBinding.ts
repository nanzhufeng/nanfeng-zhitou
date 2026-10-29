import { useEffect, useState } from 'react';
import { bindOrdinaryAccount, ordinaryAccountBindingsKey } from './ordinaryAccountBinding';

export function useOrdinaryAccountBinding(account: { authority: string; user_id: string; username: string } | null) {
  const scope = account ? JSON.stringify([account.authority, account.user_id, account.username]) : '';
  const [attempt, setAttempt] = useState(0);
  const [result, setResult] = useState({ scope: '', namespace: '', error: '' });
  useEffect(() => {
    if (!account) return;
    let active = true;
    const resolve = async () => {
      try {
        if (!window.navigator.locks) throw Error('当前环境无法安全读取账号资料，请更新应用。');
        const namespace = await window.navigator.locks.request(ordinaryAccountBindingsKey, () => {
          if (!active) return '';
          return bindOrdinaryAccount(window.localStorage, account);
        });
        if (active) setResult({ scope, namespace, error: '' });
      } catch (error) {
        if (active) setResult({ scope, namespace: '', error: error instanceof SyntaxError ? '本机账号索引无法读取，请重试。' : String(error instanceof Error ? error.message : error) });
      }
    };
    void resolve();
    const changed = (event: StorageEvent) => {
      if (event.storageArea === window.localStorage && (event.key === ordinaryAccountBindingsKey || event.key === null)) {
        setResult({ scope: '', namespace: '', error: '' });
        void resolve();
      }
    };
    window.addEventListener('storage', changed);
    return () => { active = false; window.removeEventListener('storage', changed); };
  }, [scope, attempt]);
  return { namespace: result.scope === scope ? result.namespace : '', error: result.scope === scope ? result.error : '', retry: () => setAttempt(n => n + 1) };
}
