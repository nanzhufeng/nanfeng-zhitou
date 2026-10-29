import { useEffect, useRef, useState } from 'react';
import { ordinaryWatchlistKey, removeOrdinaryWatchlistEntries, readOrdinaryWatchlist, writeOrdinaryWatchlist, type OrdinarySecurity, type OrdinaryWatchlist } from './ordinaryWatchlistStore';

export function useOrdinaryWatchlist(scope: string, source?: {known:boolean;readonly:boolean;view:OrdinaryWatchlist|null;id:string}) {
  const [state, setState] = useState<{scope: string; view: OrdinaryWatchlist | null; error: string; notice: string; busy: boolean}>({scope, view:null, error:'', notice:'', busy:false});
  const current = useRef(scope); current.current = scope;
  const generation = useRef(0);
  const pending = useRef(false);
  function refresh() {
    if (source && (!source.known || source.readonly)) { setState({scope,view:source.known?source.view:null,error:source.known?'':'普通来源未核实，请到设置核对。',notice:source.readonly?'正在查看只读恢复自选，原本地自选保持。':'',busy:false});return; }
    try { setState({scope, view:readOrdinaryWatchlist(window.localStorage, scope), error:'', notice:'', busy:false}); }
    catch { setState({scope, view:null, error:'本地自选读取失败；原记录保留，不将未知显示为没有关注。', notice:'', busy:false}); }
  }
  useEffect(() => {
    generation.current++; pending.current = false; refresh();
    const receive = (event: StorageEvent) => { if (event.storageArea === window.localStorage && (event.key === ordinaryWatchlistKey(scope) || event.key === null)) refresh(); };
    window.addEventListener('storage', receive);
    return () => { generation.current++; window.removeEventListener('storage', receive); };
  }, [scope,source?.known,source?.id,source?.readonly]);
  async function mutate(security: OrdinarySecurity | string[], followed: boolean) {
    if (source && (!source.known || source.readonly) || pending.current || state.scope !== scope || !state.view || state.error) return false;
    const issued = generation.current;
    if (!navigator.locks) { setState(s => ({...s, error:'当前本地存储缺少多窗口安全锁，不能保存自选。请使用支持的应用环境。'})); return false; }
    pending.current = true; setState(s => ({...s, busy:true, error:'', notice:''}));
    try {
      const view = await navigator.locks.request(ordinaryWatchlistKey(scope), () => {
        if (current.current !== scope || generation.current !== issued) throw Error('身份已切换');
        return Array.isArray(security)?removeOrdinaryWatchlistEntries(window.localStorage,scope,state.view!.revision,security):writeOrdinaryWatchlist(window.localStorage, scope, state.view!.revision, security, followed);
      });
      if (current.current === scope && generation.current === issued) setState({scope, view, error:'', notice:'', busy:false});
      return current.current === scope && generation.current === issued;
    } catch {
      if (current.current === scope && generation.current === issued) setState(s => ({...s, busy:false, notice:'', error:'自选保存结果未核实或版本冲突，请刷新核对后再操作。'}));
      return false;
    } finally { if (current.current === scope && generation.current === issued) pending.current = false; }
  }
  const displayed=source&&!source.known?{scope,view:null,busy:false,error:'普通来源未核实，请到设置核对。',notice:''}:source?.readonly?{scope,view:source.view,busy:false,error:'',notice:'正在查看只读恢复自选，原本地自选保持。'}:state.scope===scope?state:{scope,view:null,busy:false,error:'',notice:''};
  return {state:displayed, refresh, setFollowed:(security:OrdinarySecurity,followed:boolean)=>mutate(security,followed), removeMany:(ids:string[])=>mutate(ids,false), readonly:Boolean(source?.readonly||source&&!source.known)};
}
