import type {RefObject} from 'react';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './workspace-raw-source-reading.css';
export type WorkspaceRawSource={id:string;name:string;raw:number[];raw_sha256?:string};
/** Show the original archived bytes as text, without executing or rewriting them. */
export function WorkspaceRawSourceReading({source,title,backLabel,onBack,reader,note}:{source:WorkspaceRawSource;title:string;backLabel:string;onBack:()=>void;reader:RefObject<HTMLElement|null>;note?:string}){return <section ref={reader} className="workspace-raw-source-reading" aria-label={title}><WorkspaceSectionHeading title={title} backLabel={backLabel} onBack={onBack}/><p>{source.name}</p>{note&&<p>{note}</p>}<details><summary>原件标识</summary><WorkspaceRecordFields rows={[["原件记录",source.id],["原件校验值（SHA-256）",source.raw_sha256??'未提供']]}/></details><pre>{new TextDecoder().decode(new Uint8Array(source.raw))}</pre></section>}
