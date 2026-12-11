import {useId,useLayoutEffect,useRef,useState} from 'react';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {WorkspaceConfirmDialog} from './WorkspaceConfirmDialog';
import {WorkspaceCloseButton} from './WorkspaceCloseButton';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';
import {watchlistNoteLimit} from './watchlistManagementStore';
import './watchlist-quick-edit.css';

type QuickPage='menu'|'note'|'remove';
type Props={
 entry:OrdinarySecurity;pinned:boolean;note:string;
 busy:boolean;disabled:boolean;error:string;noteChanged:boolean;
 onPin:()=>void;onNote:(value:string)=>void;
 onSaveNote:()=>void;onManage:()=>void;onManageGroups:()=>void;onRemove:()=>void;
 onClose:()=>void;onReset:()=>void;onRefresh:()=>void;
};
const titles={note:'备注',remove:'移出自选'};

export function WatchlistQuickEdit({entry,pinned,note,busy,disabled,error,noteChanged,onPin,onNote,onSaveNote,onManage,onManageGroups,onRemove,onClose,onReset,onRefresh}:Props){
 const [page,setPage]=useState<QuickPage>('menu'),formId=useId();
 const content=useRef<HTMLDivElement>(null);
 const restoreOrigin=useRef<QuickPage>('menu');
 const blocked=disabled||busy;
 function open(next:Exclude<QuickPage,'menu'>){
  restoreOrigin.current=next;
  setPage(next);
 }
 function close(){if(!busy)onClose();}
 function back(){
  if(busy)return;
  if(page==='menu')onClose();
  else{onReset();setPage('menu');}
 }
 useMobileBack(true,back,70);
 useLayoutEffect(()=>{
  if(page==='note')content.current?.querySelector('textarea')?.focus({preventScroll:true});
  else if(page==='menu'&&restoreOrigin.current!=='menu'){
   content.current?.querySelector<HTMLButtonElement>(`[data-quick-page="${restoreOrigin.current}"]`)?.focus({preventScroll:true});
  }else if(page!=='menu')content.current?.focus({preventScroll:true});
 },[page]);

 const title=page==='menu'?entry.name:titles[page];
 return <WorkspaceConfirmDialog label={page==='menu'?`自选操作 · ${entry.name}`:title} title={title}
  onCancel={back} className="watchlist-quick-edit-dialog" focusTitleOnOpen dismissOnBackdrop={page==='menu'}
  headerAction={<WorkspaceCloseButton label="关闭自选操作" disabled={busy} onClose={close}/>}
  actions={page==='menu'?undefined:<>
   <button type="button" disabled={busy} onClick={back}>取消</button>
   {page==='remove'?<button type="button" className="danger-button" disabled={blocked} onClick={onRemove}>确认移出</button>:
    <button type="submit" form={formId} disabled={blocked||!noteChanged}>{busy?'正在保存…':'保存'}</button>}
  </>}>
  <div className="watchlist-quick-edit" ref={content} tabIndex={-1}>
   {page==='menu'?<div className="quick-edit-menu">
    <label className="quick-edit-pin"><WorkspaceIcon name="star"/><span>置顶</span>
     <input type="checkbox" role="switch" checked={pinned} disabled={blocked} onChange={onPin}/>
    </label>
    <button type="button" className="quick-edit-menu-row quick-edit-remove" data-quick-page="remove" disabled={blocked} onClick={()=>open('remove')}>
     <WorkspaceIcon name="close"/><span>移出自选</span>
    </button>
    <button type="button" className="quick-edit-menu-row" disabled={blocked} onClick={onManageGroups}>
     <WorkspaceIcon name="holdings"/><span>修改分组</span><WorkspaceIcon name="arrow"/>
    </button>
    <button type="button" className="quick-edit-menu-row" disabled={busy} onClick={onManage}>
     <WorkspaceIcon name="settings"/><span>编辑自选</span><WorkspaceIcon name="arrow"/>
    </button>
    <button type="button" className="quick-edit-menu-row" data-quick-page="note" disabled={blocked} onClick={()=>open('note')}>
     <WorkspaceIcon name="file"/><span>备注</span>{note.trim()&&<small>已填写</small>}<WorkspaceIcon name="arrow"/>
    </button>
   </div>:page==='remove'?<p>将 {entry.name} 移出自选？已保存的研究记录仍保留。</p>:
    <form id={formId} onSubmit={event=>{event.preventDefault();if(!blocked&&noteChanged)onSaveNote();}}>
      <textarea aria-label={`${entry.name}的备注`} placeholder="写下这只证券的备注" value={note}
       maxLength={watchlistNoteLimit} rows={4} disabled={blocked} onChange={event=>onNote(event.target.value)}/>
    </form>}
   {error&&<div role="alert"><p>{error}</p><button type="button" disabled={busy} onClick={onRefresh}>重新读取自选</button></div>}
  </div>
 </WorkspaceConfirmDialog>;
}
