import {WorkspaceIcon} from './WorkspaceIcon';
import './workspace-page-heading.css';
export function WorkspacePageHeading({title,onBack,backLabel='返回上一页',className=''}:{title:string;onBack:()=>void;backLabel?:string;className?:string}){return <header data-navigation-depth="detail" className={`workspace-page-heading ${className}`}><button type="button" aria-label={backLabel} onClick={onBack}><WorkspaceIcon name="arrow"/></button><h1>{title}</h1></header>;}
