import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import { useState } from 'react';
import type { Security } from './Ledger';
export type WatchlistEntry = { catalog: string; instrument: string; listing: string; changed_ms: number; security: Security | null };
export type SecuritiesWatchlistView = { revision: number; entries: WatchlistEntry[] };
export type WatchlistState = { view: SecuritiesWatchlistView | null; busy: boolean; error: string; notice: string };
export function SecuritiesWatchlist({ state, securities, readonly, onRefresh, onSet, onResearch }: {
  state: WatchlistState; securities: Security[]; readonly: boolean; onRefresh: () => void;
  onSet: (catalog: string, listing: string, followed: boolean) => void; onResearch: (instrument: string) => void;
}) {
  const [query, setQuery] = useState('');
  const isFollowed = (s: Security) => state.view?.entries.some(e => e.catalog === s.catalog && e.listing === s.listing);
  const candidates = query.trim() ? securities.filter(s => `${s.symbol} ${s.name} ${s.venue}`.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())) : [];
  return <section className="securities-watchlist" aria-label="证券自选">
    <WorkspaceSectionHeading title="我的自选" actions={<button type="button" aria-label="刷新自选" title="刷新自选" disabled={state.busy} onClick={onRefresh}><WorkspaceIcon name="sync"/></button>}/>
    <p>关注记录保存在当前身份的加密库。选择证券即可关注；不要求建立估值或观察任务。</p>
    {state.busy && <p role="status">正在核对自选…</p>}
    {state.error && <p role="alert">{state.error}</p>}
    {state.notice && <p role="status">{state.notice}</p>}
    {!state.view && !state.busy && <p>尚未读取自选，请刷新；未读取不等于没有关注。</p>}
    {state.view && !state.view.entries.length && <p>当前身份尚未关注证券。搜索已有证券后加入自选。</p>}
    <label>找股票或 ETF<input aria-label="搜索自选证券" value={query} onChange={e => setQuery(e.target.value)} placeholder="代码、名称或市场" /></label>
    {query.trim() && <div aria-label="证券搜索结果">
      {!candidates.length && <p>当前证券目录没有匹配项，请到投资终端登记可靠证券身份。</p>}
      {candidates.map(s => <article key={`${s.catalog}:${s.listing}`}><strong>{s.symbol} · {s.name}</strong><p>{s.venue} · {s.currency}</p><button type="button" disabled={readonly || state.busy || !state.view || !!state.error || isFollowed(s)} onClick={() => onSet(s.catalog, s.listing, true)}>{isFollowed(s) ? '已关注' : '加入自选'}</button></article>)}
    </div>}
    <div aria-label="已关注证券">{state.view?.entries.map(e => <article key={`${e.catalog}:${e.listing}`}>
      <strong>{e.security ? `${e.security.symbol} · ${e.security.name}` : '证券目录暂不可读'}</strong>
      <p>{e.security ? `${e.security.venue} · ${e.security.currency}` : `上市身份 ${e.listing}`} · 行情待读取</p>
      <div className="actions"><button type="button" disabled={!e.security || state.busy} onClick={() => onResearch(e.instrument)}>查看研究</button><button type="button" disabled={readonly || state.busy || !!state.error} onClick={() => onSet(e.catalog, e.listing, false)}>移出自选</button></div>
    </article>)}</div>
    {readonly && <p>当前处于只读状态或另有未完成草稿，自选保持可读。</p>}
  </section>;
}
