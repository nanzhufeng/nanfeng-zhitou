import {useLayoutEffect,useRef,type ReactNode} from 'react';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import './research-reading-collection.css';

export type ResearchReadingRecord={id:string;title:string;description:string};
/** Navigation only: original records and document validation remain with the reader. */
export function ResearchReadingCollection({label,scope,active,records,children,emptyMessage,backPriority,listFooter,openRecord,onOpenRecord}:{label:string;scope:string;onOpenRecord?:(id:string)=>void;openRecord?:{id:string;revision:number}|null;active:boolean;records:ResearchReadingRecord[];emptyMessage?:string;backPriority?:number;listFooter?:ReactNode;children:(id:string)=>ReactNode}){
 const reading=useWorkspaceSourceReading<string,HTMLElement>({active,scope,backPriority});
 const received=useRef<typeof openRecord>(undefined);
 useLayoutEffect(()=>{if(!active||!openRecord||received.current===openRecord||!records.some(row=>row.id===openRecord.id))return;const trigger=[...reading.root.current?.querySelectorAll<HTMLButtonElement>('[data-research-record]')??[]].find(button=>button.dataset.researchRecord===openRecord.id);if(trigger){received.current=openRecord;reading.open(openRecord.id,trigger);onOpenRecord?.(openRecord.id)}},[active,scope,openRecord,records]);
 const selected=records.find(record=>record.id===reading.reading);
 return <section ref={reading.root} className="research-reading-collection" aria-label={`${label}记录`}>
  <div hidden={Boolean(selected)} className="research-reading-records">
   {!records.length?<p role="status">{emptyMessage??`当前证券没有已保存的${label}。`}</p>:records.map(record=><button type="button" key={record.id} data-research-record={record.id} className="research-reading-record" onClick={event=>{reading.open(record.id,event.currentTarget);onOpenRecord?.(record.id)}}>
    <WorkspaceIcon name={['候选','问题','日志'].includes(label)?'note':'file'}/><span><strong>{record.title}</strong><small>{record.description}</small></span><WorkspaceIcon name="arrow"/>
   </button>)}
   {listFooter}
  </div>
  {selected&&<section ref={reading.reader} className="research-reading-record-detail" aria-label={`${label}单条阅读`}>
   <WorkspaceSectionHeading title={selected.title} onBack={reading.close} backLabel={`返回${label}列表`}/>
   {children(selected.id)}
  </section>}
 </section>;
}
