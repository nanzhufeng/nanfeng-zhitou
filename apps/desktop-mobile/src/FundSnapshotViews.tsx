import {FundAccountAnalysis} from './AccountAnalysisWorkspace';
import {snapshotMetrics} from './fundSnapshotMetrics';
import {assetMoney} from './assetMoney';
import {useState} from 'react';
import {FundHoldingsView,FundSummaryView} from './FundAssetPageView';
import {priceSnapshot,sumMoney,money,decimal,type FundNavHistory} from './fundSnapshot';
import type {SavedFundSnapshot} from './fundSnapshotStore';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {useMobileBack} from './mobileBack';
import './fund-snapshot-assets.css';
type Props={saved:SavedFundSnapshot[];histories:Record<string,FundNavHistory>;masked:boolean};
export function snapshotPrices({saved,histories}:Omit<Props,'masked'>){return snapshotMetrics(saved,histories).rows;}
export function FundSnapshotSummary(props:Props&{onMask:()=>void}){
 const m=snapshotMetrics(props.saved,props.histories);
 const dates=m.dates.length>1?`估值日期 ${m.dates[0]} — ${m.dates.at(-1)}`:m.dates[0]?`估值日期 ${m.dates[0]}`:'';
 return <FundSummaryView masked={props.masked} onMask={props.onMask} total={m.total} totalLabel="基金资产" currency="CNY" scopeLabel={dates} sourceNavigation={null} latest={m.latest} latestDate={m.dayDate} latestLabel={m.latestDates.length>1?'最新披露日收益':undefined} held={m.held} cumulative={m.cumulative} latestRate={m.latestRate} heldRate={m.heldRate} cumulativeRate={m.cumulativeRate}/>;
}
export function FundSnapshotAnalysis(props:Props&{onBack:()=>void;request?:import('./fundSnapshotStore').SnapshotRequest;scope?:string}){
 const accounts=[...new Map(props.saved.map(s=>[s.account,{id:s.account,label:s.snapshot.channel}])).values()];
 return <FundAccountAnalysis key={(props.scope??'')+accounts.map(a=>a.id).sort().join(':')} scope={props.scope??''} account={accounts.map(a=>a.id).sort().join(':')} accounts={accounts} histories={props.histories} request={props.request} masked={props.masked} onBack={props.onBack}/>;
}
export function FundSnapshotHoldings(props:Props&{busy:boolean;errors:Record<string,string>;onRefresh?:()=>void;onImport:()=>void;active:boolean}){
 const [platform,setPlatform]=useState(''),[selected,setSelected]=useState('');const rows=snapshotPrices(props),current=rows.find(r=>r.saved.account+':'+r.row.code===selected);
 useMobileBack(props.active&&!!current,()=>setSelected(''),40);
 const amount=(s?:string)=>props.masked?'••••':s===undefined?'待补录':assetMoney(s);
 if(current){const {row,saved,price}=current,h=props.histories[row.code];return <section className="fund-snapshot-detail" data-navigation-depth="detail"><WorkspaceSectionHeading title={row.name} onBack={()=>setSelected('')} backLabel="返回基金持仓"/><dl>{[['购买渠道',saved.snapshot.channel],['基金代码',row.code],['真实份额',row.shares?amount(row.shares):'截图未提供'],['最新净值',h?.points.at(-1)?.nav??'更新中'],['净值日期',price.date??'—'],['持仓金额',amount(price.value)],['日收益',amount(price.latest)],['持仓收益',amount(price.held)],['累计收益',amount(price.cumulative)]].map(([k,v])=><div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl>{price.reason&&<p role="status">{price.reason}</p>}<p>{row.shares?'按已核对份额与公开净值计算。':'份额未提供，按截图金额与同一基金净值比例计算当前金额；未生成确认份额或交易。'}</p><p>净值来源：天天基金 · {h?new Date(h.fetchedMs).toLocaleString('zh-CN'):'尚未取得'}。QDII 按披露日期更新，不是盘中实时净值。</p><details><summary>原始截图</summary>{saved.snapshot.sources.map(s=><figure key={s.sha256}>{s.image&&<img className="fund-calibration-image" src={s.image} alt={s.name}/>}<figcaption>{s.name}</figcaption></figure>)}</details><button type="button" onClick={props.onImport}>用新截图校准</button></section>}
 return <><FundHoldingsView onRefresh={props.onRefresh} refreshing={props.busy} portfolioTotal={snapshotMetrics(props.saved,props.histories).total??null} masked={props.masked} currencyLabel="人民币 CNY" platform={platform} onPlatform={setPlatform} platforms={props.saved.map(s=>({id:s.account,label:s.snapshot.channel}))} rows={rows.filter(r=>!platform||r.saved.account===platform).map(({saved,row,price,latestDate,latestRate,heldRate,cumulativeRate})=>({id:saved.account+':'+row.code,name:row.name,channel:saved.snapshot.channel,currency:'CNY',estimated:price.value,latestRate,heldRate,cumulativeRate,latest:price.latest,latestDate,held:price.held,cumulative:price.cumulative,onOpen:()=>setSelected(saved.account+':'+row.code)}))}/>{rows.filter(r=>r.price.reason||props.errors[r.row.code]).map(r=><p role="status" key={r.saved.account+r.row.code}>{r.row.name}：{props.errors[r.row.code]??r.price.reason}</p>)}</>;
}
