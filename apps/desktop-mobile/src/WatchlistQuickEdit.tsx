import {useState} from 'react';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {WorkspaceConfirmDialog} from './WorkspaceConfirmDialog';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';
import './watchlist-quick-edit.css';
export function WatchlistQuickEdit({entry,pinned,groups,options,busy,disabled,error,dirty,onPinned,onGroups,onSave,onRemove,onClose,onRefresh}:{entry:OrdinarySecurity;pinned:boolean;groups:string[];options:{id:string;name:string}[];busy:boolean;disabled:boolean;error:string;dirty:boolean;onPinned:(value:boolean)=>void;onGroups:(value:string[])=>void;onSave:()=>void;onRemove:()=>void;onClose:()=>void;onRefresh:()=>void}){
 const [removing,setRemoving]=useState(false);const close=()=>{if(!busy)onClose()};
 useMobileBack(true,()=>{if(!busy){if(removing)setRemoving(false);else onClose()}},70);
 return <WorkspaceConfirmDialog label={removing?'移出自选':'快速编辑自选'} title={removing?'移出自选':'快速编辑'} onCancel={close} className="watchlist-quick-edit-dialog" dismissOnBackdrop headerAction={<button type="button" aria-label="关闭快速编辑" disabled={busy} onClick={close}><WorkspaceIcon name="close"/></button>} actions={removing?<><button type="button" disabled={busy} onClick={()=>setRemoving(false)}>取消</button><button type="button" className="danger-button" disabled={disabled||busy} onClick={onRemove}>确认移出</button></>:<><button type="button" disabled={busy} onClick={close}>取消</button><button type="submit" form="watchlist-quick-edit-form" disabled={disabled||busy||!dirty}>{busy?'正在保存…':'保存'}</button></>}>
  <div className="watchlist-quick-edit"><div className="quick-edit-security"><strong>{entry.name}</strong><span>{entry.symbol} · {entry.venue}</span></div>
   {removing?<p>将这只证券移出自选？已保存的研究记录仍保留。</p>:<form id="watchlist-quick-edit-form" onSubmit={event=>{event.preventDefault();if(!busy&&!disabled&&dirty)onSave()}}>
    <label className="quick-edit-pin"><WorkspaceIcon name="star"/><span>置顶</span><input type="checkbox" role="switch" checked={pinned} disabled={disabled||busy} onChange={event=>onPinned(event.target.checked)}/></label>
    <fieldset disabled={disabled||busy}><legend>所属分组<span>可多选</span></legend>{options.length?<div className="quick-edit-groups">{options.map(group=><label key={group.id} className={groups.includes(group.id)?'is-selected':undefined}><input type="checkbox" checked={groups.includes(group.id)} onChange={()=>onGroups(groups.includes(group.id)?groups.filter(id=>id!==group.id):[...groups,group.id])}/><WorkspaceIcon name="check"/><span>{group.name}</span></label>)}</div>:<p>尚未创建分组，可在自选管理中新建。</p>}</fieldset>
    <button type="button" className="quick-edit-remove" disabled={disabled||busy} onClick={()=>setRemoving(true)}><WorkspaceIcon name="close"/>移出自选</button>
   </form>}{error&&<div role="alert"><p>{error}</p><button type="button" disabled={busy} onClick={onRefresh}>重新读取自选</button></div>}
  </div>
 </WorkspaceConfirmDialog>;
}
