import {createRoot} from 'react-dom/client';
import {useState} from 'react';
import {PreviewShell} from './PreviewShell';
import {SecurityPageLayout} from '../src/SecurityPageLayout';
import {SecurityFinancialTabs} from '../src/SecurityFinancialTabs';
import {EarningsExpectationsView} from '../src/EarningsExpectationsView';
const previewSeries=[{x:0,value:12,label:'12.00',date:'09-10'},{x:7/30,value:12.10,label:'12.10',date:'09-17'},{x:23/30,value:12.25,label:'12.25',date:'10-03'},{x:1,value:12.40,label:'12.40',date:'10-10'}];
function Preview(){
 const [metric,onMetric]=useState('EPS'),[year,onYear]=useState('FY2027');const previewOnly=()=>undefined;const specimen=metric==='EPS'&&year==='FY2027';
 return <PreviewShell page="watchlist"><div className="earnings-layout-preview-frame"><SecurityPageLayout name="微软" symbol="MSFT" description="Microsoft Corporation" price="421.80" change="+0.62%" primary="财务" onPrimary={previewOnly} onBack={previewOnly}><SecurityFinancialTabs page="盈利预期" onPage={previewOnly}/><EarningsExpectationsView metric={metric} onMetric={onMetric} year={year} onYear={onYear} years={['FY2027','FY2028']} unit={metric==='EPS'?'美元/股':'美元'} asOf={specimen?'2026-10-10':undefined} current={specimen?{value:'12.40',date:'10-10'}:undefined} changes={specimen?[{days:7,percent:'+1.22%',tone:'up',amount:'+0.15 美元/股',history:'10-03：12.25 → 12.40'},{days:30,percent:'+3.33%',tone:'up',amount:'+0.40 美元/股',history:'09-10：12.00 → 12.40'},{days:90,note:'历史不足',history:'07-12：暂无可比较数据'}]:undefined} series={specimen?previewSeries:undefined} range={specimen?{min:12,max:12.4}:undefined} historyGap={specimen} onDetails={previewOnly} onResearch={previewOnly} onReminders={previewOnly}/></SecurityPageLayout></div></PreviewShell>;
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
