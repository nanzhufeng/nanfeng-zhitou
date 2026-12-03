import React,{useEffect} from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {BrokerStatementAssets} from '../src/BrokerStatementAssets';
import {BrokerAccountAnalysis,FundAccountAnalysis} from '../src/AccountAnalysisWorkspace';
import {BrokerCredentialsContext} from '../src/BrokerTokenSettings';
import {AssetDisplaySessionProvider} from '../src/AssetDisplaySession';
import {AssetLiveContext} from '../src/AssetSourceContext';
import '../src/InvestmentWorkspace';
// All optional visual scenarios are isolated synthetic fixtures; no user database.
const b=await (await fetch('/__analysis_fixture')).json();
const options=new URLSearchParams(location.search),visual=options.has('visual'),preview=options.has('preview'),formal=options.has('formal'),snapshotFund=options.get('kind')==='snapshot',fund=formal||snapshotFund||options.get('kind')==='fund';
if(options.get('formal')==='series'){b.fund_report=b.formal_series_report;b.fund_summary=b.formal_series_summary;b.fund_accounts=b.formal_series_accounts;}
const scope='qa-owner',cache=new Map(),account=snapshotFund?b.snapshot_fund_accounts.map((a:{id:string})=>a.id).sort().join(':'):formal?b.fund_accounts.map((a:{id:string})=>a.id).sort().join(':'):fund?'channel-a:channel-b':b.report.account;
const rows=visual?[
 {...b.report.rows[0],conid:'long',symbol:fund?'000001':'SYN-A',name:fund?'示例全球多元资产配置基金人民币份额（渠道甲）':'示例全球半导体设备与先进制造股份有限公司',closed:false,profit:preview?'12840.75':'123456789012345.67',value:'73450.12'},
 {...b.report.rows[0],conid:'loss',symbol:fund?'000002':'SYN-B',name:fund?'示例稳健债券基金':'示例科技',closed:false,profit:'-2350.26',rate:'-0.1356',value:'38200.80'},
 {...b.report.rows[0],conid:'flat',symbol:fund?'000003':'SYN-C',name:fund?'示例指数基金':'示例指数 ETF',closed:false,profit:'0',rate:'0',value:'12460.10'},
 {...b.report.rows[0],conid:'closed',name:fund?'示例历史赎回基金':'示例已清仓证券'},
 {...b.report.rows[0],conid:'unknown',name:fund?'示例待披露基金':'示例资料待补证券',profit:null,rate:null,closed:false,value:'9000'},
].map((r,i)=>fund?{...r,account:i%2?'channel-b':'channel-a',channel:i%2?'渠道乙':'渠道甲',category:'FUND',currency:'CNY'}:r):formal?b.fund_report.rows:b.report.rows;
const report={...(preview?b.all_report:b.report),...(visual?{snapshot:null}:{}),rows,principal_return:{principal:'100000',net_profit:'20000',rate:{lower:'0.2',upper:'0.2'},issue:null},principal_dates:['2026-09-30']};
const fundReport=snapshotFund?b.snapshot_fund_report:formal?b.fund_report:{...report,version:'fund-account-analysis-v1',accounts:['channel-a','channel-b']};
cache.set('analysis:'+(fund?'fund':'broker')+':'+scope+':'+account+':reading',{tab:options.get('tab')??(fund?'基金盈亏':'个股盈亏'),period:formal||snapshotFund||preview?'全部':'自定义',from:formal||snapshotFund||preview?'':'2026-09-01',to:formal||snapshotFund||preview?'':'2026-09-30',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0});
const benchmarkRead=async(id:string)=>{const reply=await fetch('/__analysis_market?id='+encodeURIComponent(id));if(!reply.ok)throw Error('isolated history unavailable');return reply.json()};
const request=async (o:Record<string,unknown>)=>{
 if(options.has('failure')&&String(o.action).endsWith('account_analysis'))throw Error('isolated read failure');
 if(o.action==='ibkr_screenshot_read')return {};
 if(o.action==='broker_month_statement_read')return {broker_statement:b.display};
 if(o.action==='broker_account_analysis')return {broker_account_analysis:visual?report:o.from_date===null?b.all_report:b.report};
 if(o.action==='fund_ledger_account_analysis')return {fund_account_analysis:options.get('formal')==='series'&&o.from_date===o.to_date&&o.to_date&&b.formal_series_days?.[String(o.to_date)]?b.formal_series_days[String(o.to_date)]:b.fund_report};
 if(o.action==='fund_account_analysis'&&snapshotFund)return {fund_account_analysis:o.from_date===o.to_date&&o.to_date&&b.snapshot_fund_days?.[String(o.to_date)]?b.snapshot_fund_days[String(o.to_date)]:b.snapshot_fund_report};
 if(o.action==='fund_account_analysis')return {fund_account_analysis:{...fundReport,accounts:o.accounts,rows:rows.filter(r=>(o.accounts as string[]).includes(r.account))}};
 throw Error('Unexpected isolated request: '+o.action);
};
const channel={scope,owner:'1'.repeat(32),month:async()=>({view:b.view,status:'read'}),request:async()=>({revision:1,references:[],configured:true})};
function Qa(){useEffect(()=>{const root=document.querySelector('main.workspace-product');root?.setAttribute('data-skin',options.get('skin')??'classic');root?.setAttribute('data-up',options.get('up')??'red')},[]);return <PreviewShell page="portfolio"><AssetDisplaySessionProvider scope={scope} active displayCache={cache}><AssetLiveContext.Provider value={false}><BrokerCredentialsContext.Provider value={channel as never}>{fund?<FundAccountAnalysis scope={scope} account={account} request={request as never} ledgerSummary={formal?b.fund_summary:undefined} benchmarkRead={benchmarkRead} histories={snapshotFund?Object.fromEntries(Object.entries(b.snapshot_fund_histories).map(([code,h])=>[code,{...(h as object),name:'合成基金',fetchedMs:1780000000030}])):undefined} accounts={snapshotFund?b.snapshot_fund_accounts:formal?b.fund_accounts:[{id:'channel-a',label:'渠道甲'},{id:'channel-b',label:'渠道乙'}]} masked={options.has('masked')} onBack={()=>history.back()}/>:visual?<BrokerAccountAnalysis scope={scope} account={account} rawId={b.report.selected_raw_id} source={b.view.source} request={request as never} benchmarkRead={benchmarkRead} masked={options.has('masked')} onBack={()=>history.back()}/>:<BrokerStatementAssets request={request as never} benchmarkRead={benchmarkRead}/>}</BrokerCredentialsContext.Provider></AssetLiveContext.Provider></AssetDisplaySessionProvider></PreviewShell>}
createRoot(document.getElementById('root')!).render(<Qa/>);
