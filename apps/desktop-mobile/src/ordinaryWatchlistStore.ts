export type OrdinarySecurity = { id: string; symbol: string; name: string; venue: string; currency: string; kind: 'stock' | 'etf' };
export type OrdinaryWatchlist = { version: 1; revision: number; entries: (OrdinarySecurity & { changed_ms: number })[] };
const allowed = new Set(['id', 'symbol', 'name', 'venue', 'currency', 'kind', 'changed_ms']);
export function ordinaryWatchlistKey(scope: string) { return `nanfeng.ordinary-watchlist.v1:${encodeURIComponent(scope)}`; }

// Display-only search state stays with the existing ordinary watchlist owner.
// It is not part of the followed securities, their revision, or a financial backup.
const filterKey=(scope:string)=>`nanfeng.ordinary-watchlist-filter.v1:${encodeURIComponent(scope)}`;
export function readOrdinaryWatchlistFilter(storage:Pick<Storage,'getItem'>,scope:string|undefined):string {
  if(!scope)return '';
  try {
    const raw=storage.getItem(filterKey(scope));if(!raw||raw.length>2048)return '';
    const value=JSON.parse(raw);
    return value&&typeof value==='object'&&!Array.isArray(value)&&Object.keys(value).sort().join(',')==='query,version'
      &&value.version===1&&typeof value.query==='string'&&value.query.length<=256?value.query:'';
  } catch {return '';}
}
export function writeOrdinaryWatchlistFilter(storage:Pick<Storage,'setItem'>,scope:string|undefined,query:string):void {
  if(!scope||query.length>256)return;
  try {storage.setItem(filterKey(scope),JSON.stringify({version:1,query}));}catch {/* Search remains usable without persistence. */}
}
export function validateOrdinaryWatchlist(value: unknown): OrdinaryWatchlist {
  const v = value as OrdinaryWatchlist;
  if (!v || v.version !== 1 || !Number.isSafeInteger(v.revision) || v.revision < 0 || !Array.isArray(v.entries) || v.entries.length > 500 || Object.keys(v).some(k => !['version', 'revision', 'entries'].includes(k))) throw Error('本地自选格式无法核实；原记录保留。');
  const ids = new Set<string>();
  for (const e of v.entries) {
    if (!e || Object.keys(e).some(k => !allowed.has(k)) || typeof e.symbol !== 'string' || !/^[A-Z0-9.^_-]{1,24}$/.test(e.symbol) || typeof e.name !== 'string' || !e.name.trim() || e.name.length > 80 || !['US', 'HK', 'CN'].includes(e.venue) || !['USD', 'HKD', 'CNY'].includes(e.currency) || !['stock', 'etf'].includes(e.kind) || e.id !== `${e.venue}:${e.symbol}:${e.currency}:${e.kind}` || !Number.isSafeInteger(e.changed_ms) || e.changed_ms <= 0 || ids.has(e.id)) throw Error('本地自选身份或时间无法核实；原记录保留。');
    ids.add(e.id);
    if (e.currency !== ({US:'USD',HK:'HKD',CN:'CNY'} as Record<string,string>)[e.venue]) throw Error('本地自选市场与币种不一致；原记录保留。');
  }
  return v;
}
export function readOrdinaryWatchlist(storage: Pick<Storage, 'getItem'>, scope: string): OrdinaryWatchlist {
  const raw = storage.getItem(ordinaryWatchlistKey(scope));
  return raw === null ? { version: 1, revision: 0, entries: [] } : validateOrdinaryWatchlist(JSON.parse(raw));
}
export function removeOrdinaryWatchlistEntries(storage:Pick<Storage,'getItem'|'setItem'>,scope:string,expected:number,ids:string[]):OrdinaryWatchlist {
  const previous=readOrdinaryWatchlist(storage,scope),selected=new Set(ids);
  if(previous.revision!==expected||!ids.length||selected.size!==ids.length||ids.some(id=>!previous.entries.some(e=>e.id===id)))throw Error('自选已变化，请刷新后重试。');
  const next=validateOrdinaryWatchlist({...previous,revision:previous.revision+1,entries:previous.entries.filter(e=>!selected.has(e.id))}),raw=JSON.stringify(next);
  storage.setItem(ordinaryWatchlistKey(scope),raw);
  if(storage.getItem(ordinaryWatchlistKey(scope))!==raw)throw Error('保存结果未核实，请刷新自选。');
  return next;
}
export async function snapshotOrdinaryWatchlist(storage: Pick<Storage, 'getItem'>, locks: Pick<LockManager, 'request'> | undefined, scope: string, current: () => boolean): Promise<OrdinaryWatchlist> {
  if (!locks) throw Error('当前环境缺少自选安全锁，不能创建普通备份。');
  return locks.request(ordinaryWatchlistKey(scope), () => {
    if (!current()) throw Error('普通资料范围已变化，旧备份未创建。');
    return validateOrdinaryWatchlist(JSON.parse(JSON.stringify(readOrdinaryWatchlist(storage, scope))));
  });
}
export function writeOrdinaryWatchlist(storage: Pick<Storage, 'getItem' | 'setItem'>, scope: string, expected: number, security: OrdinarySecurity, followed: boolean, at = Date.now()): OrdinaryWatchlist {
  const previous = readOrdinaryWatchlist(storage, scope);
  if (previous.revision !== expected) throw Error('自选已在其他窗口变化，请刷新后再操作。');
  const exists = previous.entries.some(e => e.id === security.id);
  if (exists === followed) return previous;
  const entry = { id: security.id, symbol: security.symbol, name: security.name, venue: security.venue, currency: security.currency, kind: security.kind, changed_ms: at };
  const next = validateOrdinaryWatchlist({ version: 1, revision: previous.revision + 1, entries: followed ? [...previous.entries, entry] : previous.entries.filter(e => e.id !== security.id) });
  const raw = JSON.stringify(next);
  storage.setItem(ordinaryWatchlistKey(scope), raw);
  if (storage.getItem(ordinaryWatchlistKey(scope)) !== raw) throw Error('本地自选保存回执不一致，请刷新核对。');
  return next;
}
