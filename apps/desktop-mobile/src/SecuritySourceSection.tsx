import type {ReactNode,Ref} from 'react';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import './security-source-section.css';
export function SecuritySourceSection({open,rootRef,onBack,children,title='资料来源',label='证券资料来源',backLabel='返回原位置'}:{open:boolean;rootRef:Ref<HTMLElement>;onBack:()=>void;children:ReactNode;title?:string;label?:string;backLabel?:string}){return <section className="security-original-sources" aria-label={label} ref={rootRef} hidden={!open}><WorkspaceSectionHeading className="security-sources-heading" title={title} onBack={onBack} backLabel={backLabel}/>{children}</section>;}
