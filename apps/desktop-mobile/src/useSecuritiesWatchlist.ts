import { useEffect, useRef, useState } from 'react';
import type { LedgerResponse } from './Ledger';
import type { WatchlistState, SecuritiesWatchlistView } from './SecuritiesWatchlist';
function validate(view: SecuritiesWatchlistView | undefined): SecuritiesWatchlistView {
  if (!view || !Number.isSafeInteger(view.revision) || view.revision < 0 || !Array.isArray(view.entries)) throw Error('自选回执无效');
  const ids = new Set<string>();
  for (const e of view.entries) {
    if (!e || !e.catalog || !e.instrument || !e.listing || !Number.isSafeInteger(e.changed_ms) || e.changed_ms < 0) throw Error('自选身份或时间缺失');
    const id = JSON.stringify([e.catalog, e.listing]);
    if (ids.has(id)) throw Error('重复自选身份');
    ids.add(id);
    if (e.security && (e.security.catalog !== e.catalog || e.security.instrument !== e.instrument || e.security.listing !== e.listing)) throw Error('自选证券身份不一致');
  }
  return view;
}
export function useSecuritiesWatchlist(scope: string, enabled: boolean, active: boolean, request: (operation: Record<string, unknown>) => Promise<LedgerResponse>) {
  const [state, setState] = useState<WatchlistState>({ view: null, busy: false, error: '', notice: '' });
  const bridge = useRef(request); bridge.current = request;
  const generation = useRef(0), pending = useRef(false);
  async function refresh() {
    if (!enabled || pending.current) return;
    const current = generation.current;
    pending.current = true;
    setState(s => ({ ...s, busy: true, error: '', notice: '' }));
    try {
      const response = await bridge.current({ action: 'watchlist_view' });
      const view = validate(response.watchlist_view);
      if (current === generation.current) setState({ view, busy: false, error: '', notice: '' });
    } catch {
      if (current === generation.current) setState({ view: null, busy: false, error: '自选读取失败，请刷新核对；未读取不等于没有关注。', notice: '' });
    } finally { if (current === generation.current) pending.current = false; }
  }
  async function setFollowed(catalog: string, listing: string, followed: boolean) {
    if (!enabled || pending.current || !state.view || state.error) return;
    const current = generation.current;
    pending.current = true;
    setState(s => ({ ...s, busy: true, error: '', notice: '' }));
    try {
      const response = await bridge.current({ action: 'watchlist_set', expected_revision: state.view.revision, catalog, listing, followed });
      const view = validate(response.watchlist_view);
      const actual = view.entries.some(e => e.catalog === catalog && e.listing === listing);
      if (actual !== followed || view.revision < state.view.revision) throw new Error('自选回执不一致。');
      if (current === generation.current) setState({ view, busy: false, error: '', notice: followed ? '已加入当前身份自选。' : '已移出自选；研究与观察任务保留。' });
    } catch {
      if (current === generation.current) setState(s => ({ ...s, busy: false, error: '自选保存结果未核实，请刷新核对后再操作。', notice: '' }));
    } finally { if (current === generation.current) pending.current = false; }
  }
  useEffect(() => {
    generation.current++; pending.current = false;
    setState({ view: null, busy: false, error: '', notice: '' });
    return () => { generation.current++; pending.current = false; };
  }, [scope, enabled]);
  useEffect(() => { if (enabled && active) void refresh(); }, [scope, enabled, active]);
  return { state, refresh, setFollowed };
}
