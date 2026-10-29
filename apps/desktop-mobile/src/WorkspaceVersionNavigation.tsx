import './workspace-version-navigation.css';
/** Exact IDs remain owned by the reader; this component only presents its choices. */
export function WorkspaceVersionNavigation({label,items,value,onSelect}:{label:string;items:readonly {id:string;title:string;meta:string}[];value:string|null|undefined;onSelect:(id:string)=>void}){
 return <nav className="workspace-version-nav" aria-label={label}>{items.map(item=><button className="workspace-version-choice" type="button" key={item.id} aria-pressed={value===item.id} onClick={()=>onSelect(item.id)}><strong>{item.title}</strong><span>{item.meta}</span></button>)}</nav>;
}
