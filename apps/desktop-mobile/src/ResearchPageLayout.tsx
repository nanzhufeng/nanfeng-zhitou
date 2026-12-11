import type {ReactNode} from 'react';
import {researchNavigation,type WorkspaceView} from './workspaceNavigation';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceModuleHeading} from './WorkspaceModuleHeading';
import './research-confirmed.css';

export function ResearchPageHeading({active='research',onNavigate}:{active?:WorkspaceView;onNavigate:(view:WorkspaceView)=>void}){
 return <WorkspaceModuleHeading title="研究" className="confirmed-research-heading"><WorkspaceSectionTabs className="research-primary-tabs" label="研究分类" items={researchNavigation.map(item=>item.label)} value={researchNavigation.find(item=>item.id===active)?.label??''} currentPage onChange={label=>{const item=researchNavigation.find(item=>item.label===label);if(item)onNavigate(item.id);}}/></WorkspaceModuleHeading>;
}
export function ResearchPageLayout({children,onNavigate}:{children:ReactNode;onNavigate?:(view:WorkspaceView)=>void}){
 return <section className="confirmed-research-page" aria-label="研究工作台">
  {onNavigate&&<ResearchPageHeading onNavigate={onNavigate}/>}
  {children}
 </section>;
}
