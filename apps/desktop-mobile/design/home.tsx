import {PreviewShell} from './PreviewShell';
import {HomePageView} from '../src/HomePageView';
import {createRoot} from 'react-dom/client';
const previewOnly=()=>undefined;
// Reference examples belong only to this DEV document, never to business storage.
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="overview"><div className="home-layout-preview-frame"><HomePageView
 metrics={[{name:'恒生指数',value:'22971.93',changeAmount:'+86.97',change:'+0.38%',tone:'up',points:[{x:0,y:48},{x:30,y:56},{x:70,y:30},{x:100,y:36},{x:140,y:12},{x:180,y:18}]},{name:'标普500',value:'7757.17',changeAmount:'+16.26',change:'+0.21%',tone:'up',points:[{x:0,y:55},{x:35,y:32},{x:65,y:41},{x:100,y:22},{x:135,y:38},{x:180,y:11}]},{name:'沪深300',value:'4060.19',changeAmount:'-6.51',change:'-0.16%',tone:'down',points:[{x:0,y:15},{x:30,y:10},{x:75,y:35},{x:105,y:20},{x:145,y:49},{x:180,y:41}]}]}
 tools={(['房价对比','公司基本面','财报可视化','定投计算','美股估值','13F跟踪'] as const).map((name,i)=>({id:String(i),name,icon:(['home','building','file','calculator','asset','trend'] as const)[i],onOpen:previewOnly}))}
 reminders={[{id:'valuation',title:'补充估值依据',icon:'file',onOpen:previewOnly},{id:'report',title:'阅读财报',icon:'book',onOpen:previewOnly}]}
 /></div></PreviewShell>);
