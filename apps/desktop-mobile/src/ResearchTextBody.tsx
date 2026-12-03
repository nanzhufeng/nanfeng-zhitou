import {useMemo,useRef,useState} from 'react';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './research-text-body.css';

type Selection={before:string;excerpt:string;after:string};
const segmentLength=8000;

/** Page only the reading surface. The archived bytes and evidence offsets stay untouched. */
export function ResearchTextBody({text,selection,reading=false}:{text:string;selection?:Selection;reading?:boolean}){
 const starts=useMemo(()=>{
  const result=[0];
  if(text.length>segmentLength*2)for(let end=segmentLength;end<text.length;end+=segmentLength){
   const unit=text.charCodeAt(end);
   if(unit>=0xdc00&&unit<=0xdfff)end--;
   result.push(end);
  }
  return result;
 },[text]);
 const selectedStart=selection?.before.length??0,selectedEnd=selectedStart+(selection?.excerpt.length??0);
 const initial=starts.reduce((page,start,index)=>start<=selectedStart?index:page,0);
 const [position,setPosition]=useState<{text:string;selectedStart:number;selectedEnd:number;page:number}|null>(null);
 const page=position?.text===text&&position.selectedStart===selectedStart&&position.selectedEnd===selectedEnd?Math.min(position.page,starts.length-1):initial;
 const start=starts[page],end=starts[page+1]??text.length;
 const highlightStart=Math.max(start,selectedStart),highlightEnd=Math.min(end,selectedEnd);
 const root=useRef<HTMLDivElement>(null);
 const move=(next:number)=>{setPosition({text,selectedStart,selectedEnd,page:next});root.current?.scrollIntoView({block:'start'});};
 return <div ref={root} className="research-text-segments">
  {starts.length>1&&<WorkspaceFormActions className="research-text-navigation"><button type="button" disabled={page===0} onClick={()=>move(page-1)}>上一段</button><span aria-live="polite">第 {page+1} / {starts.length} 段</span><button type="button" disabled={page===starts.length-1} onClick={()=>move(page+1)}>下一段</button></WorkspaceFormActions>}
  <pre className={reading?'research-original-text':undefined} style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere',maxHeight:reading?undefined:400,overflow:reading?undefined:'auto'}}>{selection&&highlightEnd>highlightStart?<>{text.slice(start,highlightStart)}<mark>{text.slice(highlightStart,highlightEnd)}</mark>{text.slice(highlightEnd,end)}</>:text.slice(start,end)}</pre>
 </div>;
}
