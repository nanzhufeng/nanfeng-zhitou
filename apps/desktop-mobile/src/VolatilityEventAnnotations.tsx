import {useEffect,useLayoutEffect,useRef,useState} from 'react';
import {createPortal} from 'react-dom';
import {isTauri} from '@tauri-apps/api/core';
import {openUrl} from '@tauri-apps/plugin-opener';
import {useMobileBack} from './mobileBack';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceCloseButton} from './WorkspaceCloseButton';
import {calendarDay,type VolatilityRange} from './volatilityHistory';
import {eventGroups,type VolatilityEvent} from './volatilityEvents';

const closeLevel=new Intl.NumberFormat('zh-CN',{minimumFractionDigits:2,maximumFractionDigits:2});
const dateFormatter=new Intl.DateTimeFormat('zh-CN',{dateStyle:'long',timeZone:'UTC'});
const chineseDate=(date:string)=>dateFormatter.format(new Date(date+'T00:00:00Z'));
export function VolatilityEventAnnotations({range,events}:{range:VolatilityRange;events:VolatilityEvent[]}){
 const root=useRef<HTMLDivElement>(null),dialog=useRef<HTMLDialogElement>(null),origin=useRef<HTMLButtonElement|null>(null);
 const [width,setWidth]=useState(0),[selectedId,setSelectedId]=useState<string>(),[error,setError]=useState('');
 const groups=eventGroups(range,width,events);
 const selected=groups.find(group=>group.events.some(event=>event.id===selectedId))?.events??[];
 const active=selected.length>0;
 const close=()=>setSelectedId(undefined);
 useMobileBack(selected.length>0,close,1100);
 useLayoutEffect(()=>{const node=root.current;if(!node)return;const update=()=>setWidth(node.clientWidth);update();const observer=new ResizeObserver(update);observer.observe(node);return()=>observer.disconnect()},[]);
 useEffect(()=>{if(selectedId&&!active){setSelectedId(undefined);setError('')}},[active,selectedId]);
 useLayoutEffect(()=>{const node=dialog.current;if(!active||!node)return;node.showModal();node.querySelector<HTMLButtonElement>('button')?.focus();return()=>{node.close();if(origin.current?.isConnected)origin.current.focus({preventScroll:true})}},[active]);
 function sourceLink(url:string,label:string){
  return <a href={url} aria-label={`来源：${label}`} title={label} target="_blank" rel="noopener noreferrer" onClick={event=>{
   if(!isTauri())return;
   event.preventDefault();setError('');
   void openUrl(url).catch(()=>setError('无法打开来源，请重试。'));
  }}>来源<WorkspaceIcon name="external"/></a>;
 }
 return <div ref={root} className="vol-event-layer">
  {groups.flatMap(g=>g.events).map(event=><i key={event.id} className="vol-event-line" data-event-date={event.date} aria-hidden="true" style={{left:`${(calendarDay(event.date)-range.start)/(range.end-range.start)*100}%`}}/>)}
  {groups.map(group=><button key={group.events[0].id} type="button" className="vol-event-marker" style={{left:group.x}} aria-label={group.events.length===1?`${group.events[0].date} ${group.events[0].title}`:`${group.events.length} 项历史事件`} aria-haspopup="dialog" onClick={e=>{origin.current=e.currentTarget;setError('');setSelectedId(group.events[0].id)}}><WorkspaceIcon name="bell"/>{group.events.length>1&&<b>{group.events.length}</b>}</button>)}
  {selected.length>0&&createPortal(<dialog ref={dialog} className="vol-event-dialog" aria-label="历史事件" onCancel={e=>{e.preventDefault();close()}} onClick={e=>{if(e.target!==e.currentTarget)return;const r=e.currentTarget.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)close()}}>
   <header><h2>历史事件</h2><WorkspaceCloseButton label="关闭历史事件" onClose={close}/></header>
   <div className="vol-event-reading">
    {selected.map(event=><article key={event.id}>
     <time dateTime={event.date}>{chineseDate(event.date)}</time>
     <h3>{event.title}</h3>
     <p>{event.detail}</p>
     <div className="vol-event-footer">
      <div className="vol-event-closes" role="group" aria-label={`${chineseDate(event.marketCloses?.date??event.date)}收盘`}>
       {(['vix','vxn'] as const).map(index=>{
        const value=event.marketCloses?.[index];
        return <span className="vol-event-close" key={index}>
         {index.toUpperCase()} <strong title={value==null?'暂无官方收盘记录':undefined}>{value==null?'—':closeLevel.format(value)}</strong>
        </span>;
       })}
       {event.marketCloses&&event.marketCloses.date!==event.date&&
        <time dateTime={event.marketCloses.date} title={`${chineseDate(event.marketCloses.date)}收盘`}>{event.marketCloses.date.slice(5)} 收盘</time>}
      </div>
      {sourceLink(event.url,event.source)}
     </div>
    </article>)}
    {error&&<p role="alert">{error}</p>}
   </div>
  </dialog>,document.body)}
 </div>;
}
