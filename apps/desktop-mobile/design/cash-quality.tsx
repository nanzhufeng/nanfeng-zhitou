import {useState} from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {SecurityPageLayout} from '../src/SecurityPageLayout';
import {SecurityFinancialTabs} from '../src/SecurityFinancialTabs';
import {CashQualityView} from '../src/CashQualityView';
const specimen={asOf:'2026-06-30',currency:'USD',perShare:'10.20',perShareUnit:'美元/股',amountUnit:'十亿美元',shareUnit:'十亿股',operating:'100.00',capex:'25.00',freeCash:'75.00',dilutedShares:'7.353',shareCompensation:'12.00',sbcToFcf:'16.00',netIncome:'60.00',cfoToIncome:'1.67',fcfToIncome:'1.25'};
function Preview(){
 const [period,onPeriod]=useState('TTM'),[trendYears,onTrendYears]=useState('3年'),[trendMetric,onTrendMetric]=useState('每股自由现金流');const previewOnly=()=>undefined;
 return <PreviewShell page="watchlist"><div className="cash-quality-layout-preview-frame"><SecurityPageLayout name="微软" symbol="MSFT" description="Microsoft Corporation" price="421.80" change="+0.62%" primary="财务" onPrimary={previewOnly} onBack={previewOnly}><SecurityFinancialTabs page="每股现金质量" onPage={previewOnly}/><CashQualityView period={period} onPeriod={onPeriod} trendYears={trendYears} onTrendYears={onTrendYears} trendMetric={trendMetric} onTrendMetric={onTrendMetric} values={period==='TTM'?specimen:undefined} onDetails={previewOnly} onResearch={previewOnly} onReminders={previewOnly}/></SecurityPageLayout></div></PreviewShell>;
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
