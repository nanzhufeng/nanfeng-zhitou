import type {ReactNode} from 'react';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './workspace-form-sections.css';
import './workspace-form-layout.css';
/** Field grouping only; the enclosing form owns disabled state, values and writers. */
export function WorkspaceFormSection({title,children,actions,className=''}:{title:string;children:ReactNode;actions?:ReactNode;className?:string}){return <section className={`workspace-form-section workspace-form-layout ${className}`} role="group" aria-label={title}>{actions?<header className="workspace-form-section-heading"><h4>{title}</h4><WorkspaceFormActions>{actions}</WorkspaceFormActions></header>:<h4>{title}</h4>}<div className="workspace-form-fields">{children}</div></section>}
