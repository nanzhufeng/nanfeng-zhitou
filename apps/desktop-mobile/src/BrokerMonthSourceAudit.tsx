import {useState} from 'react';
import type {ParsedMonthSource} from './BrokerMonthParsedSource';
import './BrokerMonthSourceAudit.css';

type Family='trades'|'positions'|'cash_flows'|'dividends'|'fees'|'interest'|'corporate_actions'|'nav_snapshots';
type Field={path:string;label:string;numeric?:boolean;optional?:boolean};
const text=(path:string,label:string,optional=false):Field=>({path,label,optional});
const number=(path:string,label:string,optional=false):Field=>({path,label,numeric:true,optional});
const cashFields=[text('source_type','原来源类型'),text('money.currency','原币'),number('money.amount','原金额'),text('date_time_text','原当地时间'),text('report_date','原报表日期',true),text('description','原说明'),text('symbol','代码',true),text('conid','Conid',true)];
const families:ReadonlyArray<{key:Family;label:string;fields:ReadonlyArray<Field>}>= [
 {key:'trades',label:'成交',fields:[text('symbol','代码'),text('conid','Conid'),text('side','原买卖方向'),text('currency','原币'),number('quantity','原数量'),number('price','原成交价'),text('commission.currency','佣金币种'),number('commission.amount','原佣金'),number('taxes','原税额'),text('date_time_text','原当地成交时间'),text('settlement_date_text','原交收日期')]},
 {key:'positions',label:'持仓',fields:[text('symbol','代码'),text('conid','Conid'),text('side','原持仓方向'),text('currency','原币'),number('quantity','原数量'),number('multiplier','原乘数'),number('cost_basis_money','原成本金额'),number('mark_price','原市价'),number('position_value','原持仓价值'),number('unrealized_pnl','原未实现损益',true),text('report_date','原报告日期')]},
 {key:'cash_flows',label:'现金流',fields:cashFields},
 {key:'dividends',label:'分红',fields:cashFields},
 {key:'fees',label:'费用',fields:cashFields},
 {key:'interest',label:'利息',fields:cashFields},
 {key:'corporate_actions',label:'公司行为',fields:[text('symbol','代码'),text('conid','Conid'),text('source_type','原行为类型'),text('currency','原币'),number('quantity','原数量',true),number('amount','原金额',true),number('proceeds','原收入',true),number('value','原价值',true),text('report_date','原报告日期'),text('date_time_text','原当地时间'),text('description','原说明')]},
 {key:'nav_snapshots',label:'净值快照',fields:[text('base_currency','来源基币'),text('from_date','来源开始日期'),text('to_date','来源结束日期'),text('starting.currency','期初币种'),number('starting.amount','来源期初 NAV'),text('ending.currency','期末币种'),number('ending.amount','来源期末 NAV')]},
];
const decimal=/^-?\d+(?:\.\d+)?$/;
const navLabels:Record<string,string>={markToMarket:'按市值变动',realized:'已实现',changeInUnrealized:'未实现变动',depositsWithdrawals:'存取款',internalCashTransfers:'内部现金转移',assetTransfers:'资产转移',dividends:'股息',withholdingTax:'预扣税',interest:'利息',advisorFees:'顾问费',clientFees:'客户费',otherFees:'其他费用',commissions:'佣金',forexCommissions:'外汇佣金',transactionTax:'交易税',forexTranslation:'外汇折算',other:'其他'};
Object.assign(navLabels,{withholding871m:'871(m)预扣税',feesReceivable:'待收费用',commissionsReceivable:'待收佣金',taxReceivables:'待收税款',softDollars:'软美元余额',netForexTrading:'外汇净交易',mtmAtPaxos:'Paxos按市值变动',costAdjustments:'成本调整',transferredPnlAdjustments:'转入损益调整',carbonCredits:'碳信用',donations:'捐赠',paxosTransfers:'Paxos转账',excessFundSweep:'闲置资金归集',debitCardActivity:'借记卡活动',billPay:'账单支付',grantActivity:'授予活动',withholdingTaxCollected:'已收预扣税',changeInLiteSurchargeAccruals:'附加费应计变动',changeInCGTWithholdingAccruals:'资本利得预扣应计变动',changeInIncentiveCouponAccruals:'奖励券应计变动',brokerFees:'经纪商费用',changeInBrokerFeeAccruals:'经纪商费用应计变动',otherIncome:'其他收入',commissionsAtPaxos:'Paxos佣金',referralFee:'推荐费用',commissionCreditsRedemption:'佣金抵扣兑换',billableSalesTax:'可收销售税',corporateActionProceeds:'公司行为收入'});
function field(row:unknown,path:string):unknown{
 let current:unknown=row;
 for(const key of path.split('.')){if(typeof current!=='object'||current===null||Array.isArray(current))return undefined;current=(current as Record<string,unknown>)[key];}
 return current;
}
function valid(row:unknown,account:string,fields:ReadonlyArray<Field>,family:Family):boolean{
 if(typeof row!=='object'||row===null||Array.isArray(row)||field(row,'account')!==account||typeof field(row,'stable_id')!=='string'||!/^[0-9a-f]{64}$/.test(field(row,'stable_id') as string))return false;
 if(fields.some(spec=>{const value=field(row,spec.path);return spec.optional&&value==null?false:typeof value!=='string'||!value||value.length>2048||(spec.numeric?!decimal.test(value):/[\x00-\x1f]/.test(value))}))return false;
 if(family==='nav_snapshots'){
  const base=field(row,'base_currency');
  if(typeof base!=='string'||!/^[A-Z]{3}$/.test(base)||field(row,'starting.currency')!==base||field(row,'ending.currency')!==base)return false;
  const components=field(row,'components');
  if(typeof components!=='object'||components===null||Array.isArray(components)||Object.entries(components).some(([key,value])=>!/^[A-Za-z][A-Za-z0-9]{0,63}$/.test(key)||typeof value!=='string'||!decimal.test(value)))return false;
 }
 return true;
}
function SourceFamily({rows,account,definition}:{rows:unknown[];account:string;definition:(typeof families)[number]}){
 const [page,setPage]=useState(0);const pages=Math.max(1,Math.ceil(rows.length/20));const selected=Math.min(page,pages-1);
 return <details data-source-family={definition.key}>
  <summary>{definition.label}：{rows.length} · 仅来源</summary>
  {!rows.length&&<p>这份原件未提供此类记录，不推断为业务余额或权益为零。</p>}
  {pages>1&&<label>来源页<select aria-label={`${definition.label}来源页`} value={selected} onChange={event=>setPage(Number(event.target.value))}>{Array.from({length:pages},(_,index)=><option key={index} value={index}>{index+1} / {pages}</option>)}</select></label>}
  <div className="broker-source-audit-grid">{rows.slice(selected*20,selected*20+20).map((row,index)=>{
   const id=field(row,'stable_id');const verified=valid(row,account,definition.fields,definition.key);
   return <article className="broker-source-audit-record" key={typeof id==='string'?id:index}>
    <h5>{definition.label}来源 · {selected*20+index+1}</h5>
    {verified?<><dl>{definition.fields.map(spec=>{const value=field(row,spec.path);return <div key={spec.path}><dt>{spec.label}</dt><dd>{value==null?'未提供':value as string}</dd></div>})}</dl>
     {['cash_flows','dividends','fees','interest'].includes(definition.key)&&typeof field(row,'report_date')==='string'&&field(row,'report_date')!==(field(row,'date_time_text') as string).slice(0,8)&&<p className="hint">跨日期现金记录：所属月份按原报表日期核验，原事件时间保持不变；不自动回写历史账务。</p>}
     {definition.key==='corporate_actions'&&<p className="hint">保留原类型和数值，不推断拆并股比例、权益或现金入账。</p>}
     {definition.key==='nav_snapshots'&&<p className="hint">这是来源 NAV，不替代本地组合计算，不自动校准余额。</p>}
     {definition.key==='nav_snapshots'&&<details><summary>来源 NAV 分项</summary><dl>{Object.entries(field(row,'components') as Record<string,string>).map(([key,value])=><div key={key}><dt>{navLabels[key]??key}</dt><dd>{value}</dd></div>)}</dl>{!Object.keys(field(row,'components') as object).length&&<p>未提供额外 NAV 分项，不补零。</p>}</details>}
     {definition.key==='dividends'&&field(row,'source_type')==='Dividends'&&(field(row,'money.amount') as string).startsWith('-')&&<p className="hint">负普通股息来源可能涉及更正；须沿原权益与修订链本人审阅，未确认入账。</p>}
     {definition.key==='dividends'&&field(row,'source_type')==='Payment In Lieu Of Dividends'&&<p className="hint">PIL 是独立来源类型，不当作普通股息权益。</p>}
    </>:<p role="status">来源行未核实 · 账户或字段不匹配；金额保持未知，请核对原件与解析。</p>}
    <details><summary>来源标识</summary><code>{typeof id==='string'?id:'未提供'}</code></details>
   </article>;
  })}</div>
 </details>;
}
export function BrokerMonthSourceAudit({parsed}:{parsed:ParsedMonthSource}){
 return <section aria-label="八类来源审阅">
  <h4>逐类审阅来源</h4><p>以下是当前不可变原件的解析来源，不是已确认账务。数值保留原币和原精度；缺项不补零，不做换汇或自动入账。</p>
  {families.map(definition=><SourceFamily key={definition.key} definition={definition} rows={parsed.source[definition.key]} account={parsed.source.account}/>)}
 </section>;
}
