import {useEffect,useRef,useState,type KeyboardEvent as ReactKeyboardEvent,type PointerEvent as ReactPointerEvent} from 'react';

type Position={x:number;y:number};
type Range={start:number;end:number};
type Gesture={range:Range;x:number;y:number;distance:number;mode:'pending'|'pan'|'pinch'|'inspect'|'scroll';width:number};
const full:Range={start:0,end:1};
export function useChartViewport(resetKey:string,pointCount:number,initialRange:Range=full){
 const [state,setState]=useState<{key:string;range:Range}|null>(null),plotRef=useRef<HTMLDivElement>(null);
 const priceRef=useRef<HTMLDivElement>(null),hold=useRef<ReturnType<typeof setTimeout>|null>(null);
 const [inspection,setInspection]=useState<{key:string;point:Position}|null>(null);
 const range=state?.key===resetKey?state.range:initialRange,rangeRef=useRef(range);rangeRef.current=range;
 const pointers=useRef(new Map<number,{x:number;y:number}>()),gesture=useRef<Gesture|null>(null),frame=useRef<number|null>(null),queued=useRef<Range>(full);
 const minimum=Math.min(1,Math.max(.015,2/Math.max(1,pointCount-1)));
 function stopHold(){if(hold.current!==null)clearTimeout(hold.current);hold.current=null;}
 function inspect(clientX:number,clientY:number){
  const rect=priceRef.current?.getBoundingClientRect();
  if(!rect?.width||!rect.height)return;
  const clamp=(number:number)=>Math.min(1,Math.max(0,number));
  setInspection({key:resetKey,point:{x:clamp((clientX-rect.left)/rect.width),y:clamp((clientY-rect.top)/rect.height)}});
 }
 function update(next:Range){
  const span=Math.max(minimum,Math.min(1,next.end-next.start)),start=Math.max(0,Math.min(1-span,next.start));queued.current={start,end:start+span};
  if(frame.current===null)frame.current=requestAnimationFrame(()=>{frame.current=null;rangeRef.current=queued.current;setState({key:resetKey,range:queued.current});});
 }
 function reset(){stopHold();setInspection(null);if(frame.current!==null)cancelAnimationFrame(frame.current);frame.current=null;rangeRef.current=initialRange;setState(null);}
 function zoom(factor:number,anchor=.5){setInspection(null);const r=rangeRef.current,span=r.end-r.start,at=r.start+span*anchor;update({start:at-span*factor*anchor,end:at+span*factor*(1-anchor)});}
 useEffect(()=>{gesture.current=null;pointers.current.clear();if(frame.current!==null)cancelAnimationFrame(frame.current);frame.current=null;return()=>{stopHold();if(frame.current!==null)cancelAnimationFrame(frame.current);};},[resetKey]);
 useEffect(()=>{
  const plot=plotRef.current;if(!plot)return;
  const wheel=(event:WheelEvent)=>{if(!event.ctrlKey&&!event.metaKey)return;event.preventDefault();const rect=plot.getBoundingClientRect();zoom(event.deltaY>0?1.25:.8,Math.max(0,Math.min(1,(event.clientX-rect.left)/rect.width)));};
  const touch=(event:TouchEvent)=>{if(event.touches.length>1||gesture.current?.mode==='pan'||gesture.current?.mode==='inspect')event.preventDefault();};
  plot.addEventListener('wheel',wheel,{passive:false});plot.addEventListener('touchmove',touch,{passive:false});
  return()=>{plot.removeEventListener('wheel',wheel);plot.removeEventListener('touchmove',touch);};
 },[pointCount,resetKey]);
 function down(e:ReactPointerEvent<HTMLDivElement>){
  if(e.button!==0||!pointCount||!(e.target instanceof Node))return;
  const inPrice=priceRef.current?.contains(e.target);
  e.currentTarget.setPointerCapture(e.pointerId);pointers.current.set(e.pointerId,{x:e.clientX,y:e.clientY});
  const points=[...pointers.current.values()];
  stopHold();
  if(points.length>=2){
   setInspection(null);
   gesture.current={range:rangeRef.current,x:(points[0].x+points[1].x)/2,y:0,distance:Math.max(12,Math.abs(points[0].x-points[1].x)),mode:'pinch',width:e.currentTarget.clientWidth};
   return;
  }
  const pending:Gesture={range:rangeRef.current,x:e.clientX,y:e.clientY,distance:0,mode:'pending',width:e.currentTarget.clientWidth};
  gesture.current=pending;
  if(inPrice)hold.current=setTimeout(()=>{
   hold.current=null;
   if(gesture.current!==pending||pending.mode!=='pending')return;
   pending.mode='inspect';
   const point=pointers.current.get(e.pointerId);
   if(point)inspect(point.x,point.y);
  },420);
 }

 function move(e:ReactPointerEvent<HTMLDivElement>){
  if(!pointers.current.has(e.pointerId))return;pointers.current.set(e.pointerId,{x:e.clientX,y:e.clientY});const g=gesture.current;if(!g)return;
  if(g.mode==='inspect'){inspect(e.clientX,e.clientY);return;}
  const span=g.range.end-g.range.start;
  if(g.mode==='pinch'&&pointers.current.size>=2){
   const [a,b]=[...pointers.current.values()],rect=e.currentTarget.getBoundingClientRect(),anchor=Math.max(0,Math.min(1,(g.x-rect.left)/rect.width)),size=span*g.distance/Math.max(12,Math.abs(a.x-b.x)),at=g.range.start+span*anchor-((a.x+b.x)/2-g.x)/g.width*span;
   update({start:at-size*anchor,end:at+size*(1-anchor)});return;
  }
  const dx=e.clientX-g.x,dy=e.clientY-g.y;
  if(g.mode==='pending'&&Math.hypot(dx,dy)>8){
   stopHold();setInspection(null);
   g.mode=Math.abs(dx)>Math.abs(dy)*1.3&&pointCount>1?'pan':'scroll';
  }
  if(g.mode==='pan'){const offset=-dx/g.width*span;update({start:g.range.start+offset,end:g.range.end+offset});}
 }
 function up(e:ReactPointerEvent<HTMLDivElement>){
  if(!pointers.current.delete(e.pointerId))return;
  stopHold();
  if(gesture.current?.mode==='pending'||e.type==='pointercancel')setInspection(null);
  gesture.current=null;
 }
 const changed=Math.abs(range.start-initialRange.start)+Math.abs(range.end-initialRange.end)>1e-6;
 return {range,changed,plotRef,priceRef,reset,inspection:inspection?.key===resetKey?inspection.point:null,handlers:{onPointerDown:down,onPointerMove:move,onPointerUp:up,onPointerCancel:up,onLostPointerCapture:up,onContextMenu:(e:React.MouseEvent<HTMLDivElement>)=>{if(priceRef.current?.contains(e.target as Node))e.preventDefault();},onKeyDown:(e:ReactKeyboardEvent<HTMLDivElement>)=>{
  if(e.key==='Escape'&&inspection){e.preventDefault();setInspection(null);}else if(e.key==='0'||e.key==='Home'){e.preventDefault();reset();}else if(['+','=','-'].includes(e.key)){e.preventDefault();zoom(e.key==='-'?1.3:.7);}else if(e.key==='ArrowLeft'||e.key==='ArrowRight'){e.preventDefault();setInspection(null);const offset=(range.end-range.start)*.1*(e.key==='ArrowLeft'?-1:1);update({start:range.start+offset,end:range.end+offset});}
 }}};
}
