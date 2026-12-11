import {createRoot} from 'react-dom/client';
import {useState} from 'react';
import {PreviewShell} from './PreviewShell';
import {WatchlistPageView} from '../src/WatchlistPageView';
import {previewWatchlistSeries} from './watchlist-series';
const previewOnly=()=>undefined;
const examples=[
 {id:'microsoft',name:'微软',symbol:'MSFT',subtitle:'MSFT · 美股',venue:'US' as const,marketLabel:'美股',kind:'股票',price:'421.80',change:'+0.62%',direction:'up' as const},
 {id:'nvidia',name:'英伟达',symbol:'NVDA',subtitle:'NVDA · 美股',venue:'US' as const,marketLabel:'美股',kind:'股票',price:'118.40',change:'−0.35%',direction:'down' as const},
 {id:'tencent',name:'腾讯控股',symbol:'0700.HK',subtitle:'0700.HK · 港股',venue:'HK' as const,marketLabel:'港股',kind:'股票',price:'386.20',change:'+1.12%',direction:'up' as const},
 {id:'catl',name:'宁德时代',symbol:'300750.SZ',subtitle:'300750.SZ · A股',venue:'CN' as const,marketLabel:'A股',kind:'股票',price:'192.60',change:'−0.48%',direction:'down' as const},
 {id:'vanguard',name:'标普500ETF',symbol:'VOO',subtitle:'VOO · 美股',venue:'US' as const,marketLabel:'美股',kind:'基金',price:'487.50',change:'+0.21%',direction:'up' as const},
];
function Preview(){
 const [market,setMarket]=useState('全部'),[managing,onManaging]=useState(false);
 return <PreviewShell page="watchlist"><div className="watchlist-layout-preview-frame"><WatchlistPageView market={market} onMarket={value=>setMarket(value===market?'全部':value)} managing={managing} onManage={()=>onManaging(v=>!v)} onAdd={previewOnly} onNotes={previewOnly} onSort={previewOnly} rows={examples.map((e,i)=>({...e,points:previewWatchlistSeries[i],onOpen:previewOnly})).filter(e=>(market==='全部'||e.marketLabel===market))}/></div></PreviewShell>;
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
