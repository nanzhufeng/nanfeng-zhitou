import {WorkspaceTopbar} from '../src/WorkspaceTopbar';
import '../src/styles.css';
import '../src/compact-navigation.css';
import '../src/workspace-product.css';
import '../src/mobile-investment.css';
import '../src/approved-navigation.css';
import '../src/approved-pages.css';
import '../src/confirmed-layout.css';
import {createRoot} from 'react-dom/client';
import {ResearchPageLayout} from '../src/ResearchPageLayout';
import {ResearchIndexView} from '../src/ResearchIndexView';
import {WorkspaceIcon} from '../src/WorkspaceIcon';
import {mobileNavigation} from '../src/workspaceNavigation';
import {useState} from 'react';

// A development-only layout specimen. Examples never enter any application owner.
const examples=[
 {id:'tencent',name:'腾讯控股',symbol:'0700.HK',title:'现金流与回购',subtitle:'分红与资本回报',evidence:2,status:'草稿',date:'今天',time:'今天 14:20',record:'整理现金流与回购资料'},
 {id:'microsoft',name:'微软',symbol:'MSFT',title:'云业务与资本开支',subtitle:'增长、资本开支与现金回报',evidence:1,status:'待补资料',date:'上周',time:'上周 10:36',record:'记录资本开支问题'},
 {id:'catl',name:'宁德时代',symbol:'300750.SZ',title:'海外业务与毛利率',subtitle:'海外产能、客户与利润结构',evidence:3,status:'已记录',date:'上周',time:'上周 09:15',record:'整理海外产能的公开资料'},
];
function Preview(){
 const [filterOpen,setFilter]=useState(false),[query,onQuery]=useState('');
 const previewOnly=()=>undefined;
 return <main className="investment-workspace workspace-product" data-page="research"><section className="investment-main">
  <WorkspaceTopbar label="研究"/>

  <ResearchPageLayout onNavigate={previewOnly}><ResearchIndexView filterOpen={filterOpen} onFilter={()=>setFilter(v=>!v)} query={query} onQuery={onQuery} onNew={previewOnly} onTasks={previewOnly} loading={false} items={examples.filter(e=>`${e.name}${e.title}`.includes(query)).map(e=>({...e,onOpen:previewOnly}))} recent={examples.map(e=>({...e,title:e.record,onOpen:previewOnly}))}/></ResearchPageLayout>
  <nav className="mobile-bottom-nav" aria-label="常用功能导航">{mobileNavigation.map(item=><button type="button" key={item.id} aria-current={item.id==='research'?'page':undefined}><WorkspaceIcon name={item.icon}/><span>{item.label}</span></button>)}</nav>
 </section></main>;
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
