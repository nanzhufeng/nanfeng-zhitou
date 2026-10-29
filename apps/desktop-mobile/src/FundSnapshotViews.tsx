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
 return <FundSummaryView masked={props.masked} onMask={props.onMask} total={m.total} totalLabel="基金资产" currency="CNY" scopeLabel={dates} sourceNavigation={null} latest={m.latest} latestDate={m.dayDate} held={m.held} cumulative={m.cumulative} latestRate={m.latestRate} heldRate={m.heldRate} cumulativeRate={m.cumulativeRate}/>;
}
export function FundSnapshotAnalysis(props:Props&{onBack:()=>void}){
 const rows=snapshotPrices(props),total=rows.every(r=>r.price.value!==undefined)?sumMoney(rows.map(r=>r.price.value!)):undefined;
 const show=(s?:string)=>props.masked?'••••':s??'—';
 return <section data-navigation-depth="detail" className="fund-snapshot-detail"><WorkspaceSectionHeading title="基金资产分析" onBack={props.onBack} backLabel="返回基金资产"/><dl>{props.saved.map(s=>{const priced=rows.filter(r=>r.saved.account===s.account),value=priced.every(r=>r.price.value!==undefined)?sumMoney(priced.map(r=>r.price.value!)):undefined;return <div key={s.account}><dt>{s.snapshot.channel} · {s.snapshot.rows.length} 笔</dt><dd>{show(value)} CNY</dd><dt>相对截图变化</dt><dd>{show(value?money(decimal(value)-decimal(sumMoney(s.snapshot.rows.map(r=>r.amount)))):undefined)}</dd></div>})}<div><dt>基金资产</dt><dd>{show(total)} CNY</dd></div><div><dt>相对截图合计变化</dt><dd>{show(total?money(decimal(total)-decimal(sumMoney(props.saved.flatMap(s=>s.snapshot.rows.map(r=>r.amount))))):undefined)} CNY</dd></div></dl><p>待识别资产：{show(sumMoney(props.saved.map(s=>s.snapshot.unallocated??'0')))} CNY。</p><p>变化按各基金最新披露净值计算。这里比较持仓价值，不把截图后未提供的交易、现金分红或份额变化视为零。</p><details><summary>校准来源与日期</summary>{props.saved.map(s=><section key={s.id}><h3>{s.snapshot.channel} · {s.snapshot.asOf}</h3><p>{s.snapshot.rows.length} 笔，截图合计 {show(s.snapshot.total)} CNY</p>{s.snapshot.sources.map(source=><p key={source.sha256}>{source.name}</p>)}</section>)}</details></section>;
}
export function FundSnapshotHoldings(props:Props&{busy:boolean;errors:Record<string,string>;onRefresh:()=>void;onImport:()=>void;active:boolean}){
 const [platform,setPlatform]=useState(''),[selected,setSelected]=useState('');const rows=snapshotPrices(props),current=rows.find(r=>r.saved.account+':'+r.row.code===selected);
 useMobileBack(props.active&&!!current,()=>setSelected(''),40);
 const amount=(s?:string)=>props.masked?'••••':s===undefined?'待补录':assetMoney(s);
 if(current){const {row,saved,price}=current,h=props.histories[row.code];return <section className="fund-snapshot-detail" data-navigation-depth="detail"><WorkspaceSectionHeading title={row.name} onBack={()=>setSelected('')} backLabel="返回基金持仓"/><dl>{[['购买渠道',saved.snapshot.channel],['基金代码',row.code],['真实份额',row.shares?amount(row.shares):'截图未提供'],['最新净值',h?.points.at(-1)?.nav??'更新中'],['净值日期',price.date??'—'],['持仓金额',amount(price.value)],['日收益',amount(price.latest)],['持仓收益',amount(price.held)]].map(([k,v])=><div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl>{price.reason&&<p role="status">{price.reason}</p>}<p>{row.shares?'按已核对份额与公开净值计算。':'份额未提供，按截图金额与同一基金净值比例计算当前金额；未生成确认份额或交易。'}</p><p>净值来源：天天基金 · {h?new Date(h.fetchedMs).toLocaleString('zh-CN'):'尚未取得'}。QDII 按披露日期更新，不是盘中实时净值。</p><details><summary>原始截图</summary>{saved.snapshot.sources.map(s=><figure key={s.sha256}>{s.image&&<img className="fund-calibration-image" src={s.image} alt={s.name}/>}<figcaption>{s.name}</figcaption></figure>)}</details><button type="button" onClick={props.onImport}>用新截图校准</button></section>}
 return <><FundHoldingsView onRefresh={props.onRefresh} refreshing={props.busy} portfolioTotal={snapshotMetrics(props.saved,props.histories).total??null} masked={props.masked} currencyLabel="人民币 CNY" platform={platform} onPlatform={setPlatform} platforms={props.saved.map(s=>({id:s.account,label:s.snapshot.channel}))} rows={rows.filter(r=>!platform||r.saved.account===platform).map(({saved,row,price,latestRate,heldRate,cumulativeRate})=>({id:saved.account+':'+row.code,name:row.name,channel:saved.snapshot.channel,currency:'CNY',estimated:price.value,latestRate,heldRate,cumulativeRate,latest:price.latest,latestDate:price.date??row.navDate,held:price.held,cumulative:price.cumulative,onOpen:()=>setSelected(saved.account+':'+row.code)}))}/>{rows.filter(r=>r.price.reason||props.errors[r.row.code]).map(r=><p role="status" key={r.saved.account+r.row.code}>{r.row.name}：{props.errors[r.row.code]??r.price.reason}</p>)}</>;
}
