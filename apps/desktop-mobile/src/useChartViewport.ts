import {useEffect,useRef,useState,type KeyboardEvent as ReactKeyboardEvent,type PointerEvent as ReactPointerEvent} from 'react';

type Range={start:number;end:number};
type Gesture={range:Range;x:number;y:number;distance:number;mode:'pending'|'pan'|'pinch';width:number};
const full:Range={start:0,end:1};
export function useChartViewport(resetKey:string,pointCount:number){
 const [state,setState]=useState({key:resetKey,range:full}),plotRef=useRef<HTMLDivElement>(null);
 const range=state.key===resetKey?state.range:full,rangeRef=useRef(range);rangeRef.current=range;
 const pointers=useRef(new Map<number,{x:number;y:number}>()),gesture=useRef<Gesture|null>(null),frame=useRef<number|null>(null),queued=useRef<Range>(full);
 const minimum=Math.min(1,Math.max(.015,2/Math.max(1,pointCount-1)));
 function update(next:Range){
  const span=Math.max(minimum,Math.min(1,next.end-next.start)),start=Math.max(0,Math.min(1-span,next.start));queued.current={start,end:start+span};
  if(frame.current===null)frame.current=requestAnimationFrame(()=>{frame.current=null;rangeRef.current=queued.current;setState({key:resetKey,range:queued.current});});
 }
 function reset(){if(frame.current!==null)cancelAnimationFrame(frame.current);frame.current=null;rangeRef.current=full;setState({key:resetKey,range:full});}
 function zoom(factor:number,anchor=.5){const r=rangeRef.current,span=r.end-r.start,at=r.start+span*anchor;update({start:at-span*factor*anchor,end:at+span*factor*(1-anchor)});}
 useEffect(()=>{gesture.current=null;pointers.current.clear();if(frame.current!==null)cancelAnimationFrame(frame.current);frame.current=null;return()=>{if(frame.current!==null)cancelAnimationFrame(frame.current);};},[resetKey]);
 useEffect(()=>{
  const plot=plotRef.current;if(!plot)return;
  const wheel=(event:WheelEvent)=>{if(!event.ctrlKey&&!event.metaKey)return;event.preventDefault();const rect=plot.getBoundingClientRect();zoom(event.deltaY>0?1.25:.8,Math.max(0,Math.min(1,(event.clientX-rect.left)/rect.width)));};
  const touch=(event:TouchEvent)=>{if(event.touches.length>1||gesture.current?.mode==='pan')event.preventDefault();};
  plot.addEventListener('wheel',wheel,{passive:false});plot.addEventListener('touchmove',touch,{passive:false});
  return()=>{plot.removeEventListener('wheel',wheel);plot.removeEventListener('touchmove',touch);};
 },[pointCount,resetKey]);
 function down(e:ReactPointerEvent<HTMLDivElement>){
  if(e.button!==0||pointCount<2||(e.target instanceof Element&&e.target.closest('button,select,a,input')))return;e.currentTarget.setPointerCapture(e.pointerId);pointers.current.set(e.pointerId,{x:e.clientX,y:e.clientY});
  const points=[...pointers.current.values()];
  gesture.current=points.length>=2?{range:rangeRef.current,x:(points[0].x+points[1].x)/2,y:0,distance:Math.max(12,Math.abs(points[0].x-points[1].x)),mode:'pinch',width:e.currentTarget.clientWidth}:{range:rangeRef.current,x:e.clientX,y:e.clientY,distance:0,mode:'pending',width:e.currentTarget.clientWidth};
 }
 function move(e:ReactPointerEvent<HTMLDivElement>){
  if(!pointers.current.has(e.pointerId))return;pointers.current.set(e.pointerId,{x:e.clientX,y:e.clientY});const g=gesture.current;if(!g)return;
  const span=g.range.end-g.range.start;
  if(g.mode==='pinch'&&pointers.current.size>=2){
   const [a,b]=[...pointers.current.values()],rect=e.currentTarget.getBoundingClientRect(),anchor=Math.max(0,Math.min(1,(g.x-rect.left)/rect.width)),size=span*g.distance/Math.max(12,Math.abs(a.x-b.x)),at=g.range.start+span*anchor-((a.x+b.x)/2-g.x)/g.width*span;
   update({start:at-size*anchor,end:at+size*(1-anchor)});return;
  }
  const dx=e.clientX-g.x,dy=e.clientY-g.y;if(g.mode==='pending'&&Math.abs(dx)>8&&Math.abs(dx)>Math.abs(dy)*1.3)g.mode='pan';
  if(g.mode==='pan'){const offset=-dx/g.width*span;update({start:g.range.start+offset,end:g.range.end+offset});}
 }
 function up(e:ReactPointerEvent<HTMLDivElement>){pointers.current.delete(e.pointerId);gesture.current=null;}
 return {range,zoomed:range.end-range.start<.999999,plotRef,reset,handlers:{onPointerDown:down,onPointerMove:move,onPointerUp:up,onPointerCancel:up,onLostPointerCapture:up,onKeyDown:(e:ReactKeyboardEvent<HTMLDivElement>)=>{
  if(e.key==='0'||e.key==='Home'){e.preventDefault();reset();}else if(['+','=','-'].includes(e.key)){e.preventDefault();zoom(e.key==='-'?1.3:.7);}else if(e.key==='ArrowLeft'||e.key==='ArrowRight'){e.preventDefault();const offset=(range.end-range.start)*.1*(e.key==='ArrowLeft'?-1:1);update({start:range.start+offset,end:range.end+offset});}
 }}};
}
