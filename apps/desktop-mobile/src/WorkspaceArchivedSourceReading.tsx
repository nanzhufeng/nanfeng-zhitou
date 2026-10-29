import type {RefObject} from 'react';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import './workspace-raw-source-reading.css';
/** The existing archive renderer retains document validation and extraction. */
export function WorkspaceArchivedSourceReading({source,title,backLabel,onBack,reader}:{source:Record<string,unknown>;title:string;backLabel:string;onBack:()=>void;reader:RefObject<HTMLElement|null>}){return <section ref={reader} className="workspace-raw-source-reading" aria-label={title}><WorkspaceSectionHeading title={title} backLabel={backLabel} onBack={onBack}/><ResearchDocumentBody kind="original" fact={source} reading/></section>}
