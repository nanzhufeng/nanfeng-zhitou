import {useState} from 'react';
import {createRoot} from 'react-dom/client';
import {OrdinaryResearch} from '../src/OrdinaryResearch';
import {PreviewShell} from './PreviewShell';
import {ResearchPageHeading} from '../src/ResearchPageLayout';
import {ValuationPageView,type ValuationPageModel} from '../src/ValuationPageView';
const specimen={currency:'美元',year:'FY2027',price:'421.80',priceDate:'2026-10-14',scenarios:['372.00','446.40','520.80'] as [string,string,string],scenarioNotes:['EPS 12.40 × 30倍','EPS 12.40 × 36倍','EPS 12.40 × 42倍'] as [string,string,string],fair:['409.20','483.60'] as [string,string],ideal:'357.12',attractive:'312.48',eps:'12.40',safety:'+5.51',upside:'+5.83',drawdown:'-11.81',axis:{min:280,max:560,ticks:[300,350,400,450,500,550]}};
function Preview(){const [model,onModel]=useState<ValuationPageModel>('PE');const previewOnly=()=>undefined;return <PreviewShell page="research">{location.search.includes('empty=1')?<OrdinaryResearch embedded namespace="guest" entries={[]} onDraftChange={previewOnly} onWatchlist={previewOnly} mode="valuation" onWorkspaceNavigate={previewOnly}/>:<ValuationPageView heading={<ResearchPageHeading active="valuation" onNavigate={previewOnly}/>} name="微软" symbol="MSFT" model={model} onModel={onModel} onSwitch={previewOnly} state="草稿" data={model==='PE'?specimen:undefined} onAction={previewOnly}/>}</PreviewShell>}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
