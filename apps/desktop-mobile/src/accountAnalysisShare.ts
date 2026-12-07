import {brokerChineseName} from './brokerHoldingIdentity';
import {accountBenchmarks,benchmarkReading,analysisShareText,type BrokerAnalysis,type FundAnalysis,type SecurityProfit,type RateBounds} from './accountAnalysis';
import type {LedgerSecurityReport} from './LedgerSecurityAnalysisPanel';
import type {EastmoneyAnalysis} from './eastmoneyAnalysis';

export type ShareAnalysis=BrokerAnalysis|FundAnalysis|LedgerSecurityReport|EastmoneyAnalysis;
type Analysis=ShareAnalysis;
type Options={value:Analysis;rows:SecurityProfit[];selected?:SecurityProfit;masked:boolean;accountLabel:string;tab:string;method:string;metric:string;benchmarks:string[]};
const date=(ms:number)=>new Date(ms).toISOString().slice(0,10);
const benchmarkName=(id:string)=>accountBenchmarks.find(b=>b.id===id)?.name??id;
/** Export the already-read account result. No aggregation, return calculation or new read. */
export function accountAnalysisShare({value,rows,selected,masked,accountLabel,tab,method,metric,benchmarks}:Options):string{
 if(selected||!['收益情况','资产情况'].includes(tab))return analysisShareText(selected?[selected]:rows,masked,accountLabel,value.from_date,value.to_date);
 const scalar=(v:string|null|undefined)=>masked?'••••':v??'—';
 const money=(v:string|null|undefined,currency?:string)=>scalar(v)+(currency?' '+currency:'');
 const ratio=(v:RateBounds|null|undefined,percentage=true)=>masked?'••••':!v?'—':new Intl.NumberFormat('zh-CN',percentage?{style:'percent',maximumFractionDigits:3}:{maximumFractionDigits:4}).format(Number(v.lower));
 const lines=['账户分析 · '+accountLabel,tab];
 const monthly='activity_history' in value?value.activity_history:undefined;
 if(monthly?.length){lines.push('已绑定活动账单 · 月度来源');for(const m of monthly)lines.push(m.report.period+' 源报月度时间加权 '+(masked?'••••':m.report.reported_twr_percent_text??m.report.reported_twr_percent+'%')+'；月末净资产 '+money(m.report.nav.Total.closing,m.report.currency));lines.push('源报月度收益不替代认证累计或每日收益。');}
 const observed='observation' in value?value.observation.snapshot:null;
 if(tab==='收益情况'){
  if(observed){
   lines.push('资料日期 '+value.to_date,'资料持仓盈亏 '+money(observed.profit_cny,'CNY'),'资料当日盈亏 '+money(observed.daily_cny,'CNY'),'资料盈亏不替代完整账户历史收益。');
  }else{
   const performance=value.performance,last=performance?.points.at(-1),principal=value.principal_return;
   const currency=performance?.currency??('principal_source' in value?value.principal_source?.currency:undefined);
   const capital=method==='本金收益率';
   lines.push(capital?'本金来源日期 '+(value.principal_dates?.join('、')||'未提供'):(performance?.from_ms!=null?date(performance.from_ms):'已有来源起点')+' — '+(last?date(last.at_ms):'最新来源'));
   lines.push((capital?'累计净收益 ':'区间收益 ')+money(capital?principal?.net_profit:last?.profit,currency));
   const reported=performance?.reported_daily;const sourceRate=reported?.points.find(p=>p.at_ms===last?.at_ms);const rate=capital?principal?.rate:reported?(method==='资金加权'?sourceRate?.mwr:sourceRate?.twr):method==='资金加权'?last?.mwr_period:last?.twr.interval;
   if(reported)lines.push('券商每日来源 · 原报累计起点 '+reported.origin_date,reported.basis);
   const flexAmounts=[...(reported?.flex_amounts?[reported.flex_amounts]:[]),...reported?.recent_flex_amounts??[]];
   if(flexAmounts.length){
    const days=flexAmounts.flatMap(report=>report.days);
    lines.push(flexAmounts[0].basis,'金额来源覆盖 '+days.length+' 个有源日期；'+days.filter(d=>d.profit!=null).length+' 个分项精确闭合。');
   }
   lines.push((capital?method:method+'收益率')+' '+ratio(rate));
   if(capital)lines.push('已确认本金 '+money(principal?.principal,currency),'累计口径，不年化；时间筛选仅改变可视范围。');
   else lines.push('所选区间口径，不年化。');
   lines.push('曲线指标 '+metric);
   if(metric==='总资产')lines.push('期末总资产 '+money(last?.net_assets,currency));
   // Same endpoint and method as the on-screen benchmark reading. An absent
   // benchmark stays absent; a price return never stands in for MWR/principal.
   const at=capital&&value.principal_dates?.length===1?Date.parse(value.principal_dates[0]+'T00:00:00Z'):last?.at_ms;
   for(const id of benchmarks){
    const b=value.benchmarks?.find(b=>b.id===id),reading=b?benchmarkReading(b,at,method):undefined;
    const r=reading?.value,lead=reading?.lead;
    lines.push(benchmarkName(id)+' · '+method+' '+ratio(r),'账户与该指数差值 '+ratio(lead,false)+' 个百分点');
    if(b){
     lines.push('指数口径 '+b.currency+' · '+(b.price_return?'价格指数（不含现金分红再投资）':'来源收益口径'),
      '指数来源 '+b.source+' · '+b.timezone);
     if(b.issue)lines.push(b.issue);
     if(b.reported_daily&&!masked)lines.push(b.reported_daily.basis,b.reported_daily.origin_ms==null?'比较起点缺失':'比较起点 '+date(b.reported_daily.origin_ms));
     const issue=reading?.issue;
     if(!r&&issue&&issue!==b.issue)lines.push(issue);
    }
   }
   if(!rate)lines.push(capital&&principal?.issue?principal.issue:'尚无该口径的可核对收益率。');
  }
 }else{
  const allocation=value.allocation,snapshot='snapshot' in value?value.snapshot?.snapshot:null,summary=snapshot?.account_summary;
  if(allocation){
   lines.push('资产来源日期 '+date(allocation.at_ms),'账户净资产 '+money(allocation.net_assets,allocation.currency),'持仓市值 '+money(allocation.holdings,allocation.currency),'现金余额 '+money(allocation.cash,allocation.currency),'融资 '+money(allocation.financing,allocation.currency),'仓位 '+ratio(allocation.exposure),'前五大持仓集中度 '+ratio(allocation.top_five));
   if(!allocation.complete)lines.push('资产来源待补全。');
   for(const row of allocation.entries){const original=allocation.flex_source?.positions.find(p=>p.entry_id===row.id);const name=original?brokerChineseName({symbol:original.symbol,name:original.row.attributes.description??row.name}):allocation.flex_source?({cash:'现金',interestAccruals:'应计利息',dividendAccruals:'应计股息'}[row.name]??row.name):row.name;lines.push(name+(!allocation.flex_source&&row.channel?' · '+row.channel:'')+'：'+money(original?original.value:row.value,original?.currency??allocation.currency)+(original?'；基准币金额 '+money(row.value,allocation.currency):'')+'；权重 '+ratio(row.weight)+'；来源日期 '+date(row.source_date));}
  }else{
   if(observed)lines.push('资料日期 '+value.to_date,'资料总资产 '+scalar(observed.total_wan)+' 万元','证券市值 '+scalar(observed.securities_wan)+' 万元','可用金额 '+money(observed.available_cny,'CNY'),'现金余额 未提供','融资余额 未提供','保留来源万元精度，可用金额不代替现金余额。');
   else if(summary)lines.push('资产来源日期 '+(summary.source_date??snapshot?.source_date??'未提供'),'账户净资产 '+money(summary.net_asset,snapshot?.currency),'现金余额 '+money(summary.cash_balance,snapshot?.currency),'融资 '+money(summary.financing,snapshot?.currency),'证券市值 '+money(summary.securities_value??snapshot?.securities_value,snapshot?.currency),'杠杆 '+scalar(summary.leverage));
   else if(monthly?.length){const m=monthly.at(-1)!;lines.push('月报资产日期 '+m.report.period+' 月末','月末净资产 '+money(m.report.nav.Total.closing,m.report.currency));for(const [key,label] of [['Cash','现金'],['Stock','股票资产']])lines.push(label+' '+money(m.report.nav[key]?.closing,m.report.currency));for(const p of m.report.positions)lines.push(p.symbol+'：'+money(p.value,p.currency));}
   else lines.push('账户现金、融资与完整资产配置尚未核对。');
   for(const row of value.rows.filter(r=>!r.closed&&r.value!=null))lines.push(row.name+(row.channel?' · '+row.channel:'')+'：'+money(row.value,row.currency));
  }
  const risk=value.risk;
  if(risk){
   const reported=risk.reported_daily;
   if(reported){
    lines.push('原报每日收益波动 '+ratio(reported.volatility),'原报每日平均收益 '+ratio(reported.mean_return),'券商每日时间加权收益 · '+reported.samples+' 个原报日期 · 不年化','来源收益率未作本软件算法认证；仅本次所选原报日期，不推断交易日，不替代认证收益、夏普比率或指数关联。');
    if(!masked)lines.push('券商日源指纹 '+reported.source_sha256);
    if(reported.source_dates.length)lines.push('原报日期 '+date(reported.source_dates[0])+' — '+date(reported.source_dates.at(-1)!));
    lines.push(...reported.issues);
   }
   lines.push((reported?'软件核对风险 · ':'账户风险 · ')+risk.samples+' 个统计区间 · '+(risk.annualized?'年化':'不年化'),'区间收益波动 '+ratio(risk.volatility),'夏普比率 '+ratio(risk.sharpe,false));
   lines.push(risk.sampling==='trading_sessions'?'采样口径 每个交易区间':risk.interval_ms?'采样口径 每区间 '+risk.interval_ms/86400000+' 天':'采样区间尚未完整');
   if(risk.reference){
    const reference=risk.reference;
    lines.push('无风险参考收益（每区间小数） '+scalar(reference.per_interval),
     reference.sampling==='trading_sessions'?'参考适用区间 每个交易区间':reference.interval_ms?'参考适用区间 每区间 '+reference.interval_ms/86400000+' 天':'参考适用区间未提供',
     '参考来源 '+(masked?'••••':reference.source));
   }
   if(risk.from_ms!=null&&risk.to_ms!=null)lines.push('风险区间 '+date(risk.from_ms)+' — '+date(risk.to_ms));
   const readable=(text:string)=>text.replace(/\bSharpe\b/g,'夏普比率').replace(/\bBeta\b/g,'贝塔系数');
   for(const b of risk.beta){
    lines.push('贝塔系数 · '+benchmarkName(b.id)+' '+ratio(b.value,false));
    if(b.issue)lines.push(benchmarkName(b.id)+'：'+readable(b.issue));
   }
   for(const issue of new Set(risk.issues))lines.push(readable(issue));
  }else lines.push('账户历史风险尚未核对。');
 }
 return lines.join('\n');
}
