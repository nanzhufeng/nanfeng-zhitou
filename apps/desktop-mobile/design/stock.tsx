import {createRoot} from 'react-dom/client';
import {useState} from 'react';
import {PreviewShell} from './PreviewShell';
import {SecurityPageLayout} from '../src/SecurityPageLayout';
import {StockOverviewView} from '../src/StockOverviewView';
import {previewStockSeries} from './stock-series';
function Preview(){
 const [period,onPeriod]=useState('1日');const previewOnly=()=>undefined;
 return <PreviewShell page="watchlist"><div className="stock-layout-preview-frame"><SecurityPageLayout name="微软" symbol="MSFT" description="Microsoft Corporation" price="421.80" change="+0.62%" primary="概览" onPrimary={previewOnly} onBack={previewOnly}><StockOverviewView period={period} onPeriod={onPeriod} onSources={previewOnly} series={previewStockSeries} range={{min:410,max:425}} labels={['09:30','10:30','11:30','13:00','14:00','15:00','16:00'].map((label,i)=>({label,x:i/6}))}/></SecurityPageLayout></div></PreviewShell>;
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
