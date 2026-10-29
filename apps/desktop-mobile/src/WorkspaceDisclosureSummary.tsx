import type {ReactNode} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import './workspace-disclosure-summary.css';
export function WorkspaceDisclosureSummary({children,hidden=false}:{children:ReactNode;hidden?:boolean}){return <summary hidden={hidden} className="workspace-disclosure-summary"><span>{children}</span><WorkspaceIcon name="arrow"/></summary>}
