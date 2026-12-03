import type {ReactNode} from 'react';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import './settings-confirmed.css';
import './settings-reference.css';
export function SettingsPageLayout({title,backLabel='返回上一页',onBack,children}:{title:string;backLabel?:string;onBack:()=>void;children:ReactNode}){
 return <div className="workspace-page settings-page confirmed-settings-page settings-reference-page"><WorkspacePageHeading className="settings-detail-heading" title={title} backLabel={backLabel} onBack={onBack}/>{children}</div>;
}
