import {useState} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import {MARKET_TOOLS} from './MarketToolRegistry';
import type {HomeTool} from './HomePageView';
import {ResearchToolPreview} from './ResearchToolPreview';
import './research-tools.css';
const filters=['全部','市场与估值','企业与机构','策略回测'] as const;
export function ResearchToolSection({tools}:{tools:HomeTool[]}){
 const [filter,setFilter]=useState<(typeof filters)[number]>('全部');
 const cards=tools.map((tool,index)=>({tool,meta:MARKET_TOOLS.find(item=>item.id===tool.id)??MARKET_TOOLS[index],index}));
 return <section className="research-tools" aria-label="南枫研究工具台">
  <header className="research-tools-heading"><h2><WorkspaceIcon name="building"/>南枫研究工具台</h2>
   <nav className="research-tool-filters" aria-label="研究工具分类">{filters.map(value=><button type="button" data-research-tool-filter key={value} aria-pressed={filter===value} onClick={()=>setFilter(value)}>{value}{value==='全部'&&<span>{tools.length}</span>}</button>)}</nav>
  </header>
  <div className="research-tool-grid">{cards.filter(({meta})=>filter==='全部'||meta?.category===filter).map(({tool,meta,index})=><button type="button" key={tool.id} className="research-tool-card" data-tool-id={tool.id} data-tool-kind={meta?.preview} aria-label={`${tool.name}，${meta?.action??'打开网站'}`} onClick={tool.onOpen}>
   <span className="research-tool-identity"><WorkspaceIcon name={tool.icon}/><span><strong>{tool.name}</strong><span className="research-tool-purpose">{meta?.purpose}</span></span><span className="research-tool-number" aria-hidden="true">{String(index+1).padStart(2,'0')}</span></span>
   <ResearchToolPreview kind={meta?.preview??'assets'}/>
   <span className="research-tool-footer"><span className="research-tool-tags">{meta?.tags.map(tag=><span key={tag}>{tag}</span>)}</span><span className="research-tool-action">{meta?.action??'打开网站'}<WorkspaceIcon name="external"/></span></span>
  </button>)}</div>
 </section>;
}
