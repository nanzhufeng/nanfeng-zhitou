import deleteIcon from './assets/material/delete-outline.svg';
import {useEffect,useRef,useState} from 'react';
import type {OrdinaryWatchlist} from './ordinaryWatchlistStore';
import {currentWatchlistManagement,orderedWatchlist,type WatchlistManagement,type WatchlistManagementAction} from './watchlistManagementStore';
import {WorkspaceConfirmDialog} from './WorkspaceConfirmDialog';
import {useMobileBack} from './mobileBack';
import './watchlist-management.css';
function ManagementIcon({kind}:{kind:'back'|'top'|'drag'|'edit'|'plus'}){return <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d={kind==='back'?'m14 5-7 7 7 7':kind==='top'?'M5 4h14M12 21V8m-6 6 6-6 6 6':kind==='drag'?'M4 6h16M4 12h16M4 18h16':kind==='plus'?'M12 5v14M5 12h14':'m4 16 12-12 4 4L8 20H4v-4ZM14 6l4 4M4 23h16'}/></svg>}
const managementTabs=['编辑自选','管理分组'] as const;
export type WatchlistManagementTab=typeof managementTabs[number];
type Dialog={type:'create'|'rename'|'delete-group'|'assign'|'delete';id?:string};
export function WatchlistManagementPage({initialTab='编辑自选',view,layout,visibleIds,blocked,busy,error,onSave,onRemove,onRefresh,onClose}:{initialTab?:WatchlistManagementTab;view:OrdinaryWatchlist;layout:WatchlistManagement;visibleIds:string[];blocked:boolean;busy:boolean;error:string;onSave:(action:WatchlistManagementAction)=>Promise<boolean>;onRemove:(ids:string[])=>Promise<boolean>;onRefresh:()=>void;onClose:()=>void}){
 const [tab,setTab]=useState<WatchlistManagementTab>(initialTab),[selected,setSelected]=useState<string[]>([]),[dialog,setDialog]=useState<Dialog|null>(null),[name,setName]=useState(''),[groups,setGroups]=useState<string[]>([]),[dragId,setDragId]=useState<string|null>(null),[dropTarget,setDropTarget]=useState<string|null>(null);
 const root=useRef<HTMLElement>(null),drag=useRef<{id:string;target:string;pointer:number;y:number;moved:boolean}|null>(null);
 const effective=currentWatchlistManagement(layout,view),rows=orderedWatchlist(view,layout).filter(e=>visibleIds.includes(e.id)),selectedIds=selected.filter(id=>rows.some(e=>e.id===id)),disabled=busy||blocked;
 useMobileBack(true,()=>{if(dialog)setDialog(null);else if(!busy)onClose()},55);
 useEffect(()=>{const origin=document.activeElement instanceof HTMLElement?document.activeElement:null;root.current?.querySelector<HTMLButtonElement>('button')?.focus();return()=>{if(origin?.isConnected)origin.focus({preventScroll:true})}},[]);
 function open(next:Dialog){setName(next.id?layout.groups.find(g=>g.id===next.id)?.name??'':'');setGroups(selectedIds.length===1?effective.members[selectedIds[0]]??[]:[]);setDialog(next);}
 async function confirm(){if(!dialog||disabled)return;let saved=false;
  if(dialog.type==='delete'){saved=await onRemove(selectedIds);if(saved)setSelected([]);}
  else if(dialog.type==='assign')saved=await onSave({type:'assign',ids:selectedIds,groups});
  else if(dialog.type==='create')saved=await onSave({type:'group-create',id:crypto.randomUUID().replaceAll('-',''),name});
  else if(dialog.type==='rename')saved=await onSave({type:'group-rename',id:dialog.id!,name});
  else saved=await onSave({type:'group-delete',id:dialog.id!});
  if(saved)setDialog(null);
 }
 const move=(id:string,delta:number)=>{const compatible=rows.filter(row=>effective.pinned.includes(row.id)===effective.pinned.includes(id)),index=compatible.findIndex(e=>e.id===id),target=compatible[index+delta];if(target)void onSave({type:'move',id,target:target.id})};
 const dialogTitle=dialog?.type==='create'?'新建分组':dialog?.type==='rename'?'重命名分组':dialog?.type==='delete-group'?'删除分组':dialog?.type==='assign'?'修改分组':'删除自选';
 return <section data-navigation-depth="detail" ref={root} data-viewport-surface="page" className="watchlist-management-page" aria-label="自选管理">
  <header><button type="button" aria-label="返回自选" disabled={busy} onClick={onClose}><ManagementIcon kind="back"/></button><h2>管理</h2><button type="button" disabled={busy} onClick={onClose}>完成</button></header>
  <nav aria-label="管理方式">{managementTabs.map(value=><button key={value} type="button" aria-pressed={tab===value} onClick={()=>setTab(value)}>{value}</button>)}</nav>
  {error&&<div className="management-error" role="alert">{error}<button type="button" disabled={busy} onClick={onRefresh}>重试</button></div>}
  {tab==='编辑自选'?<><div className="management-columns"><span>本页股票</span><span>置顶</span><span>排序</span></div><div className="management-scroll">
   {rows.map(e=><div key={e.id} data-manage-id={e.id} className={`management-stock${dragId===e.id?' is-dragging':''}${dropTarget===e.id&&dropTarget!==dragId?' is-drop-target':''}`}>
    <label><input type="checkbox" aria-label={`选择 ${e.name}`} checked={selectedIds.includes(e.id)} disabled={disabled} onChange={()=>setSelected(s=>s.includes(e.id)?s.filter(id=>id!==e.id):[...s,e.id])}/><span className="management-stock-name"><strong>{e.name}</strong><small><b>{e.venue}</b> {e.symbol}</small></span></label>
    <button type="button" className="management-pin" disabled={disabled} aria-label={`${effective.pinned.includes(e.id)?'取消置顶':'置顶'} ${e.name}`} aria-pressed={effective.pinned.includes(e.id)} onClick={()=>void onSave({type:'pin',id:e.id})}><ManagementIcon kind="top"/></button>
    <button type="button" className="management-drag" disabled={disabled} aria-label={`排序 ${e.name}`} aria-keyshortcuts="ArrowUp ArrowDown Home End" onKeyDown={event=>{if(event.key==='ArrowUp'||event.key==='ArrowDown'){event.preventDefault();move(e.id,event.key==='ArrowUp'?-1:1)}else if(event.key==='Home'||event.key==='End'){event.preventDefault();const compatible=rows.filter(row=>effective.pinned.includes(row.id)===effective.pinned.includes(e.id)),target=event.key==='Home'?compatible[0]:compatible.at(-1);if(target)void onSave({type:'move',id:e.id,target:target.id})}}}
     onPointerDown={event=>{if(disabled||event.button!==0)return;event.currentTarget.setPointerCapture(event.pointerId);drag.current={id:e.id,target:e.id,pointer:event.pointerId,y:event.clientY,moved:false};setDragId(e.id)}}
     onPointerMove={event=>{const moving=drag.current;if(!moving||moving.pointer!==event.pointerId)return;if(Math.abs(event.clientY-moving.y)>5)moving.moved=true;const scroller=root.current?.querySelector('.management-scroll'),bounds=scroller?.getBoundingClientRect();if(scroller&&bounds){if(event.clientY<bounds.top+40)scroller.scrollTop-=14;else if(event.clientY>bounds.bottom-40)scroller.scrollTop+=14;}const target=document.elementFromPoint(event.clientX,event.clientY)?.closest<HTMLElement>('[data-manage-id]')?.dataset.manageId;if(target&&effective.pinned.includes(target)===effective.pinned.includes(e.id)){moving.target=target;setDropTarget(target);}}}
     onPointerUp={event=>{const moving=drag.current;drag.current=null;setDragId(null);setDropTarget(null);if(event.currentTarget.hasPointerCapture(event.pointerId))event.currentTarget.releasePointerCapture(event.pointerId);if(moving?.moved&&moving.target!==moving.id)void onSave({type:'move',id:moving.id,target:moving.target})}}
     onPointerCancel={()=>{drag.current=null;setDragId(null)}}><ManagementIcon kind="drag"/></button>
   </div>)}{!rows.length&&<p className="management-empty">暂无自选</p>}
  </div><footer><label><input type="checkbox" aria-label="全选" disabled={disabled||!rows.length} checked={rows.length>0&&selectedIds.length===rows.length} onChange={()=>setSelected(selectedIds.length===rows.length?[]:rows.map(e=>e.id))}/>全选</label><button type="button" disabled={disabled||!selectedIds.length} onClick={()=>open({type:'assign'})}><ManagementIcon kind="edit"/>修改分组</button><button type="button" className="management-delete" disabled={disabled||!selectedIds.length} onClick={()=>open({type:'delete'})}>删除自选</button></footer></>:<div className="management-scroll management-groups">
   <button type="button" className="management-new-group" disabled={disabled} onClick={()=>open({type:'create'})}><ManagementIcon kind="plus"/>新建分组</button>
   {layout.groups.map((g,index)=><div className="management-group" key={g.id}><strong>{g.name}</strong><span>{view.entries.filter(e=>(effective.members[e.id]??[]).includes(g.id)).length}</span><button type="button" disabled={disabled||index===0} aria-label={`上移分组 ${g.name}`} onClick={()=>void onSave({type:'group-move',id:g.id,target:layout.groups[index-1].id})}><ManagementIcon kind="top"/></button><button type="button" disabled={disabled} aria-label={`重命名 ${g.name}`} title="重命名分组" onClick={()=>open({type:'rename',id:g.id})}><ManagementIcon kind="edit"/></button><button type="button" className="management-delete" disabled={disabled} aria-label={`删除分组 ${g.name}`} title="删除分组" onClick={()=>open({type:'delete-group',id:g.id})}><img className="management-delete-icon" src={deleteIcon} alt=""/></button></div>)}
  </div>}
  {dialog&&<WorkspaceConfirmDialog label={dialogTitle} title={dialogTitle} onCancel={()=>{if(!busy)setDialog(null)}} actions={<><button type="button" disabled={busy} onClick={()=>setDialog(null)}>取消</button><button type="button" disabled={disabled||(['create','rename'].includes(dialog.type)&&!name.trim())||(['assign','delete'].includes(dialog.type)&&!selectedIds.length)} onClick={()=>void confirm()}>{dialog.type==='delete'||dialog.type==='delete-group'?'删除':'保存'}</button></>}>
   {dialog.type==='create'||dialog.type==='rename'?<label className="management-group-input">分组名称<input autoFocus maxLength={24} value={name} onChange={event=>setName(event.target.value)} onKeyDown={event=>{if(event.key==='Enter'&&name.trim()&&!disabled){event.preventDefault();void confirm()}}}/></label>:dialog.type==='assign'?<div className="management-group-choices">{layout.groups.length?layout.groups.map(g=><label key={g.id}><input type="checkbox" checked={groups.includes(g.id)} onChange={()=>setGroups(s=>s.includes(g.id)?s.filter(id=>id!==g.id):[...s,g.id])}/>{g.name}</label>):<button type="button" onClick={()=>open({type:'create'})}>新建分组</button>}</div>:<p>{dialog.type==='delete'?`删除选中的 ${selectedIds.length} 只自选？研究记录保留。`:'删除此分组？组内自选和研究记录保留。'}</p>}
   {error&&<p role="alert">{error}<button type="button" disabled={busy} onClick={onRefresh}>重试</button></p>}
  </WorkspaceConfirmDialog>}
 </section>;
}
