import './workspace-section-heading.css';
/** A heading inside a workspace; keeps page navigation outside the content step. */
export function WorkspaceSectionHeading({title,onBack,backLabel='返回上一页',disabled=false,className=''}:{title:string;onBack:()=>void;backLabel?:string;disabled?:boolean;className?:string}){
 return <header data-navigation-depth="detail" className={`workspace-section-heading ${className}`}><h2 tabIndex={-1}>{title}</h2><button type="button" disabled={disabled} onClick={onBack}>{backLabel}</button></header>;
}
