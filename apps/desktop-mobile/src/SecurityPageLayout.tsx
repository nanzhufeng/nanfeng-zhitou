import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import type {ReactNode,Ref} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import './security-confirmed.css';
export const securityPrimaryTabs=['概览','财务','研究','估值','机会','AI分析'] as const;
export function SecurityPageLayout({name,symbol,description,price='—',change,primary,onPrimary,onBack,rootRef,children,backLabel='返回自选列表',quoteNote,onSearch}:{name:string;symbol:string;description:string;price?:string;change?:string;primary:string;onPrimary:(label:string)=>void;onBack:()=>void;rootRef?:Ref<HTMLElement>;children:ReactNode;backLabel?:string;quoteNote?:ReactNode;onSearch?:()=>void}){
 return <section data-navigation-depth="detail" ref={rootRef} className="security-overview security-confirmed-page" data-quote-direction={change?.startsWith('-')?'down':change?'up':'unknown'} aria-label="个股概览">
  <header className="security-page-heading"><button type="button" className="security-back" aria-label={backLabel} onClick={onBack}><WorkspaceIcon name="arrow"/></button><div className="security-title-identity"><div><div><h1>{name}</h1><span>{symbol}</span></div>{quoteNote&&<small className="security-quote-note">{quoteNote}</small>}</div></div>{onSearch&&<button type="button" className="security-heading-search" aria-label="打开证券搜索" onClick={onSearch}><WorkspaceIcon name="search"/></button>}</header>
  <WorkspaceSectionTabs className="security-primary-tabs" label="证券分类" items={securityPrimaryTabs} value={primary} onChange={onPrimary}/>
  <div className={`security-current-quote ${change?'has-change':''}`}><strong>{price}</strong>{change&&<span>{change}</span>}</div>
  {children}
 </section>;
}
