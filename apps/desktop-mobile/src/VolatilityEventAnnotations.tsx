import {useEffect,useLayoutEffect,useRef,useState} from 'react';
import {createPortal} from 'react-dom';
import {isTauri} from '@tauri-apps/api/core';
import {openUrl} from '@tauri-apps/plugin-opener';
import {useMobileBack} from './mobileBack';
import {WorkspaceIcon} from './WorkspaceIcon';
import {calendarDay,type VolatilityRange} from './volatilityHistory';
import {eventGroups,type VolatilityEvent} from './volatilityEvents';
export function VolatilityEventAnnotations({range}:{range:VolatilityRange}){
 const root=useRef<HTMLDivElement>(null),dialog=useRef<HTMLDialogElement>(null),origin=useRef<HTMLButtonElement|null>(null);
 const [width,setWidth]=useState(0),[selected,setSelected]=useState<VolatilityEvent[]>([]),[error,setError]=useState('');
 const close=()=>setSelected([]);
 useMobileBack(selected.length>0,close,1100);
 useLayoutEffect(()=>{const node=root.current;if(!node)return;const update=()=>setWidth(node.clientWidth);update();const observer=new ResizeObserver(update);observer.observe(node);return()=>observer.disconnect()},[]);
 useEffect(()=>{setSelected([]);setError('')},[range.start,range.end]);
 useLayoutEffect(()=>{const node=dialog.current;if(!selected.length||!node)return;node.showModal();node.querySelector<HTMLButtonElement>('button')?.focus();return()=>{node.close();if(origin.current?.isConnected)origin.current.focus({preventScroll:true})}},[selected]);
 const groups=eventGroups(range,width);
 return <div ref={root} className="vol-event-layer">
  {groups.flatMap(g=>g.events).map(event=><i key={event.id} className="vol-event-line" data-event-date={event.date} aria-hidden="true" style={{left:`${(calendarDay(event.date)-range.start)/(range.end-range.start)*100}%`}}/>)}
  {groups.map(group=><button key={group.events[0].id} type="button" className="vol-event-marker" style={{left:group.x}} aria-label={group.events.length===1?`${group.events[0].date} ${group.events[0].title}`:`${group.events.length} 项历史事件`} aria-haspopup="dialog" onClick={e=>{origin.current=e.currentTarget;setError('');setSelected(group.events)}}><WorkspaceIcon name="bell"/>{group.events.length>1&&<b>{group.events.length}</b>}</button>)}
  {selected.length>0&&createPortal(<dialog ref={dialog} className="vol-event-dialog" aria-label="历史事件" onCancel={e=>{e.preventDefault();close()}} onClick={e=>{if(e.target!==e.currentTarget)return;const r=e.currentTarget.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)close()}}>
   <header><h2>历史事件</h2><button type="button" aria-label="关闭历史事件" onClick={close}>关闭</button></header>
   {selected.map(event=><article key={event.id}><time dateTime={event.date}>{event.date}</time><h3>{event.title}</h3><p>{event.detail}</p><a href={event.url} target="_blank" rel="noopener noreferrer" onClick={e=>{if(!isTauri())return;e.preventDefault();setError('');void openUrl(event.url).catch(()=>setError('无法打开来源，请重试。'))}}>{event.source}<WorkspaceIcon name="external"/></a></article>)}
   {error&&<p role="alert">{error}</p>}
  </dialog>,document.body)}
 </div>;
}
