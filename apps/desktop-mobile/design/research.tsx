import {PreviewShell} from './PreviewShell';
import {createRoot} from 'react-dom/client';
import {ResearchPageLayout} from '../src/ResearchPageLayout';
import {ResearchIndexView} from '../src/ResearchIndexView';
import {useState} from 'react';

// A development-only layout specimen. Examples never enter any application owner.
const examples=[
 {id:'tencent',name:'腾讯控股',symbol:'0700.HK',venue:'HK',title:'现金流与回购',subtitle:'分红与资本回报',evidence:2,status:'草稿',date:'今天',time:'今天 14:20',record:'整理现金流与回购资料'},
 {id:'microsoft',name:'微软',symbol:'MSFT',venue:'US',title:'云业务与资本开支',subtitle:'增长、资本开支与现金回报',evidence:1,status:'待补资料',date:'上周',time:'上周 10:36',record:'记录资本开支问题'},
 {id:'catl',name:'宁德时代',symbol:'300750.SZ',venue:'CN',title:'海外业务与毛利率',subtitle:'海外产能、客户与利润结构',evidence:3,status:'已记录',date:'上周',time:'上周 09:15',record:'整理海外产能的公开资料'},
];
function Preview(){
 const [filterOpen,setFilter]=useState(false),[query,onQuery]=useState('');
 const previewOnly=()=>undefined;
 return <PreviewShell page="research">
  <ResearchPageLayout onNavigate={previewOnly}><ResearchIndexView filterOpen={filterOpen} onFilter={()=>setFilter(v=>!v)} query={query} onQuery={onQuery} onNew={previewOnly} onTasks={previewOnly} loading={false} items={examples.filter(e=>`${e.name}${e.title}`.includes(query)).map(e=>({...e,onOpen:previewOnly}))} recent={examples.map(e=>({...e,title:e.record,onOpen:previewOnly}))}/></ResearchPageLayout>
 </PreviewShell>;
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
