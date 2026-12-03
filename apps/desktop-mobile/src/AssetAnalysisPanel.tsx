import {LedgerSecurityAnalysisPanel,LedgerSecurityHistoryDisclosure} from './LedgerSecurityAnalysisPanel';
import {returnRatePresentation} from './returnRatePresentation';
import {useEffect,useRef,useState} from 'react';
import type {CurrencyReport,CurrencyFrozen} from './CurrencySummaryPanel';
import {returnStatusText,type ReturnFrozen} from './PortfolioReturnsPanel';
import type {LedgerResponse} from './Ledger';
import {assetObservations,returnObservations,type AnalysisPeriod} from './assetAnalysisRead';
import {useAssetReadingAnchor} from './useAssetReadingAnchor';
import './asset-analysis-confirmed.css';
import {statusText as fundIssueText} from './FundPortfolioScopePanel';
import {WorkspaceFormActions} from './WorkspaceFormActions';
export const analysisSectionLabels:Record<string,string>={'收益情况':'收益分析','资产情况':'配置分析','个股盈亏':'个股盈亏','风险分析':'风险分析'};
const stamp=(value:number)=>new Intl.DateTimeFormat('zh-CN',{dateStyle:'medium',timeStyle:'short'}).format(value);
const sourceIssue=(value:string)=>({missing_quote:'缺少有效行情',missing_fx:'缺少有效汇率',stale_quote:'行情已过期',conflicting_quote:'行情存在冲突'} as Record<string,string>)[value]??'资料尚待核对';

export function AssetAnalysisPanel({current,request,section,period,owner}:{current?:CurrencyReport|null;request?:(r:Record<string,unknown>)=>Promise<LedgerResponse>;section:string;period:AnalysisPeriod;owner?:string}){
 const content=useRef<HTMLElement>(null);useAssetReadingAnchor(content,owner,section,period,current);
 const readKey=JSON.stringify([owner??null,current?.fingerprint??null,current?.query??null,current?.rows.map(row=>[row.account,row.currency])??null]);
 const [history,setHistory]=useState<{key:string;assets:CurrencyFrozen[];returns:ReturnFrozen[];offset:number;more:boolean}|null>(null);
 const [feedback,setFeedback]=useState({key:readKey,busy:false,message:'',retry:'read'});
 const [revision,setRevision]=useState(0);
 const generation=useRef(0),pending=useRef(false);
 const requestRef=useRef(request);requestRef.current=request;
 const available=Boolean(request),matched=history?.key===readKey;
 const assets=matched?history.assets:[],returns=matched?history.returns:[],offset=matched?history.offset:0,more=matched&&history.more;
 const busy=Boolean(current&&available&&feedback.key===readKey&&feedback.busy),message=feedback.key===readKey?feedback.message:'';
 useEffect(()=>{
  const epoch=++generation.current;let active=true;
  setHistory(previous=>previous?.key===readKey?previous:null);
  const read=requestRef.current;
  if(!current||!read){pending.current=false;setFeedback({key:readKey,busy:false,message:'',retry:'read'});return;}
  pending.current=true;setFeedback({key:readKey,busy:true,message:'',retry:'read'});
  void(async()=>{
   try{
    const a=await read({action:'summary_history'});
    if(!active||epoch!==generation.current)return;
    if(!a.summary_history)throw Error('冻结资产来源未读取');
    const b=await read({action:'portfolio_return_history_page',offset:0});
    if(!active||epoch!==generation.current)return;
    if(!b.portfolio_return_history)throw Error('冻结收益来源未读取');
    setHistory({key:readKey,assets:a.summary_history,returns:b.portfolio_return_history,offset:b.portfolio_return_history.length,more:b.portfolio_return_history.length===20});
   }catch{if(active&&epoch===generation.current)setFeedback({key:readKey,busy:false,message:'分析读取未完成，请重试。',retry:'read'});}
   finally{if(active&&epoch===generation.current){pending.current=false;setFeedback(previous=>previous.key===readKey?{...previous,busy:false}:previous);}}
  })();
  return()=>{active=false;generation.current++;pending.current=false;};
 },[readKey,available,revision]);
 async function loadMore(){
  if(!request||pending.current||!matched)return;
  const epoch=generation.current;pending.current=true;setFeedback({key:readKey,busy:true,message:'',retry:'more'});
  try{
   const r=await request({action:'portfolio_return_history_page',offset});
   if(epoch!==generation.current)return;
   if(!r.portfolio_return_history)throw Error();
   const page=r.portfolio_return_history;
   setHistory(previous=>previous?.key===readKey?{...previous,returns:[...previous.returns,...page.filter(item=>!previous.returns.some(prior=>prior.id===item.id))],offset:offset+page.length,more:page.length===20}:previous);
  }catch{if(epoch===generation.current)setFeedback({key:readKey,busy:false,message:'后续读取失败，保留原记录。',retry:'more'});}
  finally{if(epoch===generation.current){pending.current=false;setFeedback(previous=>previous.key===readKey?{...previous,busy:false}:previous);}}
 }
 const observations=current?assetObservations(current,assets,period):[];
 const periods=current?returnObservations(current,returns,period):[];
 return <section ref={content} className="asset-analysis-canvas" aria-label={section} aria-busy={busy}>
 {!current?<section className="asset-analysis-summary"><h3>尚未读取分析范围</h3><p role="status">返回资产，先读取已确认范围。</p></section>:<>
 <section className="asset-analysis-summary" aria-label="分析范围摘要"><header><h3>统计范围</h3><span>{period}</span></header>
 <dl className="asset-analysis-metrics"><div><dt>范围资产估算 · {current.query.currency}</dt><dd>{current.status==='complete_estimate'?current.total??'未知':'未完整'}</dd></div><div><dt>范围账户</dt><dd>{new Set([...current.rows.map(row=>row.account),...(current.fund_portfolio?.rows.map(row=>row.group.account)??[])]).size}<small className="asset-analysis-unit"> 个</small></dd></div><div><dt>业务截止</dt><dd className="asset-analysis-date">{stamp(current.query.at_ms)}</dd></div></dl>
 <details className="asset-analysis-sources"><summary>来源与覆盖范围</summary>
 <p>仅比较同币种、同账户与基金范围、同估值口径的记录。资产来源限最近20条；已读取收益来源 {returns.length} 条，时间筛选不代表完整历史。</p>
 <p>来源指纹 {current.fingerprint}</p>
 </details></section>
 <section className="asset-analysis-results" aria-label="分析记录"><header><h3>{section==='资产情况'?'账户配置':section==='收益情况'?'期间收益':section==='风险分析'?'风险资料':'个股收益'}</h3></header>
 <div className="asset-analysis-feedback"><p role={message?'alert':'status'} aria-live="polite">{message||(busy?'正在读取来源…':!available?'当前范围暂无法读取历史记录。':'')}{message&&matched&&feedback.retry==='read'&&<small>已显示记录仍保留。</small>}</p>{message&&<button type="button" disabled={busy} onClick={()=>feedback.retry==='more'?void loadMore():setRevision(value=>value+1)}>重新读取分析</button>}</div>
 {section==='资产情况'&&<>{current&&request&&<LedgerSecurityHistoryDisclosure current={current} request={request} period={period} section={section}/>}<div className="asset-analysis-account-grid">{current.rows.map(row=><article key={row.account}><header><strong>{row.label}</strong><span>{row.currency}</span></header><dl><div><dt>现金</dt><dd>{row.cash??'未知'}</dd></div><div><dt>持仓估值</dt><dd>{row.holdings??'未知'}</dd></div></dl>{row.issues.length>0&&<details><summary>资料缺口 · {row.issues.length} 项</summary>{row.issues.map((issue,index)=><p key={index}>{sourceIssue(issue)}<small className="asset-analysis-technical">{issue}</small></p>)}</details>}</article>)}</div>
 {current.fund_portfolio&&<><h4>范围内基金</h4><div className="asset-analysis-account-grid">{current.fund_portfolio.rows.map(row=><article key={row.group.id}><header><strong>{row.group.label}</strong><span>{row.group.fund_code}</span></header><dl><div><dt>基金权益估值 · {row.currency??'币种未知'}</dt><dd>{row.issues.length?'未知':row.value??'未知'}</dd></div><div><dt>确认份额</dt><dd>{row.confirmed_shares??'未知'}</dd></div></dl><details><summary>估值来源与口径</summary><p>{row.nav.state==='official'?'已披露净值':row.nav.state==='estimate'?'估算净值':'净值未知'} · {row.nav.nav??'未知'}{row.nav.nav_date_ms!==undefined&&<> · {stamp(row.nav.nav_date_ms)}</>}</p>{row.pending_distribution&&<p>含独立在途净额 {row.pending_distribution.amount} {row.currency}</p>}{row.issues.map((issue,index)=><p key={index}>{fundIssueText(issue.code)}</p>)}<small>范围版本 {current.fund_portfolio!.scope.id} · 持仓来源 {row.sources.join('、')}</small></details></article>)}</div>{!current.fund_portfolio.rows.length&&<p>当前范围未纳入基金，不按零持仓处理。</p>}</>}
 <h4>历史资产记录</h4>{observations.map(item=><article className="asset-analysis-history-row" key={item.id} data-reading-kind="asset" data-reading-source={item.id} data-reading-fingerprint={item.report.fingerprint}><header><time>{stamp(item.report.query.at_ms)}</time><strong>{item.report.status==='complete_estimate'?item.report.total??'未知':'未知'} {current.query.currency}</strong></header><details><summary>查看来源</summary><p>冻结来源 {item.id}</p><small>{item.report.fingerprint}</small></details></article>)}{matched&&!busy&&!message&&!observations.length&&<p className="asset-analysis-empty">所选时间范围没有匹配的冻结资产记录。</p>}</>}
 {section==='收益情况'&&<><p className="asset-analysis-note">以下为独立期间结果，不拼接为连续收益曲线。</p>{periods.map(item=><article className="asset-analysis-return-row" key={item.id} data-reading-kind="return" data-reading-source={item.id} data-reading-fingerprint={item.report.fingerprint}><header><time>{stamp(item.report.draft.query.from_ms)} — {stamp(item.report.draft.query.summary.at_ms)}</time></header><p className="asset-analysis-profit">收益金额 {item.report.result.money_pnl??'未知'} {current.query.currency}</p><dl className="asset-analysis-rates"><div><dt>时间加权收益率</dt><dd>{returnRatePresentation(item.report.result.twr)}</dd></div><div><dt>资金加权年化收益率</dt><dd>{returnRatePresentation(item.report.result.xirr.status)}</dd></div></dl><details><summary>查看来源</summary><p>冻结来源 {item.id}</p><small>{item.report.fingerprint}</small><p>时间加权：{returnStatusText(item.report.result.twr)}</p><p>资金加权年化：{returnStatusText(item.report.result.xirr.status)}</p></details></article>)}{matched&&!busy&&!message&&!periods.length&&<p className="asset-analysis-empty">所选时间范围没有匹配的冻结收益记录；不从余额变化推算收益。</p>}{more&&<WorkspaceFormActions><button disabled={busy} onClick={()=>void loadMore()}>读取更多冻结收益</button></WorkspaceFormActions>}</>}
 {section==='个股盈亏'&&current&&request&&<LedgerSecurityAnalysisPanel current={current} request={request} period={period} section={section}/>}
 {section==='风险分析'&&<><dl className="asset-analysis-risk-grid">{['集中度','最大回撤','风险评分'].map(label=><div key={label}><dt>{label}</dt><dd>未知</dd></div>)}</dl><p className="asset-analysis-note">尚无完整可核验的风险序列，集中度、回撤及风险评分保持未知。</p><details><summary>所需资料</summary><p>集中度需要完整持仓与同币种估值；回撤需要连续且口径一致的资产序列。当前快照不替代这些来源。</p></details></>}
 </section></>}
 </section>;
}
