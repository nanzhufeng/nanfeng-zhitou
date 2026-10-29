import {WorkspaceFormSection} from './WorkspaceFormSection';
import './broker-connection-settings.css';
import type {MonthDividendChannel} from './BrokerMonthDividendSource';
import {BrokerAutoStatus} from './BrokerAutoStatusView';
import {useContext,useEffect,useRef,useState} from 'react';
import type {BrokerReference,BrokerStatus} from './BrokerTokenSettings';
import {validateBrokerStatus} from './BrokerTokenSettings';
import {useJournalDraft,JournalDraftSnapshotContext} from './JournalDraftState';
import type {FileSummary} from './FileFlow';
import {BrokerMonthParsedSource,type MonthParsedReader,type MonthParsedRebuilder} from './BrokerMonthParsedSource';
import type {MonthEconomicChannel} from './BrokerMonthEconomicSource';
export type TradeTimePolicy={offset_minutes:number;settlement_clock:string;negative_commission:boolean};
export type MonthSourceReviewer=(rawId:string,source:string,policy:TradeTimePolicy,confirmed:boolean)=>Promise<FileSummary>;
export type MonthRequest={id:string;account:string;period:string;query_id:string;credential:BrokerReference;requested_ms:number};
export type MonthJob={request:MonthRequest;revision:number;state:string;reference:string|null;raw_id:string|null;failure:string|null};
export type MonthRaw={id:string;account:string;period:string;version:number;sha256:string;downloaded_ms:number;query_id:string;format:string;envelope_accepted:boolean;complete_numeric_schema_verified:boolean;parser_version:string|null;source_changed?:boolean};
export type MonthView={source:string;jobs:MonthJob[];raw:MonthRaw[];has_more:boolean};
export type BrokerAutoConfig={enabled:boolean;account:string;query_id:string;credential:BrokerReference};
export type BrokerAutoSettings={revision:number;config:BrokerAutoConfig|null;last_slot:number|null;request:MonthRequest|null};
export type MonthCommand={action:'auto_status'}|{action:'auto_save';revision:number;config:BrokerAutoConfig;confirmed:boolean}|{action:'status'}|{action:'history';cursor:string;source:string}|{action:'download'|'resume'|'cancel';request:MonthRequest;source:string;confirmed:boolean};
export type MonthReply={view:MonthView;status:string;auto?:BrokerAutoSettings};
// Only the persisted KnownFailure enum may select copy. Never reflect an
// arbitrary native/transport value, URL, response body or credential here.
const knownFailureGuidance={
 authentication:'认证失败。请在原Token设置中核对有效性，必要时由本人明确更新；本机保存不等于连接成功。',
 ip_restricted:'来源IP受限。请在券商官方设置核对允许的来源IP与当前网络；不绕过限制。',
 invalid_query:'Query ID无效。请核对本人填写的Query ID、报表配置和所选月份。',
 invalid_reference:'Reference无效。请核对原任务状态；不沿失效Reference自动续取，需要新请求时由本人明确确认。',
 rate_limited:'请求受到限流。请等待服务允许后再核对原任务，不反复发送请求。',
 unavailable:'服务暂不可用。请稍后核对原任务状态；已归档原件保持不变。',
 invalid_response:'返回内容未通过校验。请核对Query、账户与月份；HTTP成功不表示原件有效或财务完整。',
 redirect_refused:'重定向已拒绝。请求只允许固定官方服务，不跟随其他地址；请核对原任务与服务配置。',
 too_large:'原件超出受支持大小。请核对Query范围和月份，不反复下载或扩大安全上限。',
 credential_echo:'返回内容疑似包含凭据，已拒绝。请在原Token设置中核对，必要时由本人撤销或更新；不展示返回内容。'
} as const;
function monthFailureGuidance(failure:unknown){
 const reason=typeof failure==='string'&&Object.prototype.hasOwnProperty.call(knownFailureGuidance,failure)
  ? knownFailureGuidance[failure as keyof typeof knownFailureGuidance]
  : '失败原因尚未核实。请核对Token、Query与所选月份，不将未知原因当作已确认的认证或网络问题。';
 return reason+' 请先读取单月状态核对原任务；不会自动重发或入账。';
}
export type MonthChannel={defaultOpen?:boolean;scope:string;owner:string;readCredentials:()=>Promise<BrokerStatus>;request:(command:MonthCommand)=>Promise<MonthReply>;reviewTrades?:MonthSourceReviewer;onOpenSource?:(file:FileSummary)=>void;readParsed?:MonthParsedReader;rebuildParsed?:MonthParsedRebuilder;economic?:MonthEconomicChannel;dividend?:MonthDividendChannel};
const states:Record<string,string>={prepared:'请求已准备',requesting:'Send结果尚未核实，不自动重发',request_unknown:'Send结果未知，不自动重发',generating:'Reference已保存，可明确续取',get_unknown:'Get结果未知，Reference已保留',downloaded:'月报已下载',quarantined:'原件已隔离，不可确认入账',cancelled:'已取消后续请求',failed:'本次请求失败'};
function validate(value:MonthView,owner:string){
 if(!/^[0-9a-f]{64}$/.test(value?.source)||!Array.isArray(value.jobs)||value.jobs.length>100||!Array.isArray(value.raw)||value.raw.length>100||typeof value.has_more!=='boolean')throw Error('单月状态未核实');
 for(const job of value.jobs)if(!/^[0-9a-f]{32}$/.test(job.request?.id)||job.request.credential?.owner!==owner||!Number.isSafeInteger(job.revision)||job.revision<0||!states[job.state])throw Error('单月身份或状态未核实');
 for(const raw of value.raw)if(!/^[0-9a-f]{64}$/.test(raw.id)||!/^[0-9a-f]{64}$/.test(raw.sha256)||!Number.isSafeInteger(raw.version)||raw.version<1)throw Error('单月原件版本未核实');return value;
}
function previousMonth(){const now=new Date();return new Date(Date.UTC(now.getUTCFullYear(),now.getUTCMonth()-1,1)).toISOString().slice(0,7)}
function maskAccount(value:string){return '••••'+(value.length>4?value.slice(-4):'')}
function MonthTradeSource({raw,source,review,onOpen}:{raw:MonthRaw;source:string;review:MonthSourceReviewer;onOpen?:MonthChannel['onOpenSource']}){
 const [offset,setOffset]=useState(''),[clock,setClock]=useState(''),[commission,setCommission]=useState(''),[confirmed,setConfirmed]=useState(false),[waiting,setWaiting]=useState(false),[prepared,setPrepared]=useState<FileSummary|null>(null),[message,setMessage]=useState('');
 const alive=useRef(true);useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);
 useJournalDraft(Boolean(prepared||offset||clock||commission||confirmed||waiting));
 function edit(run:()=>void){run();setConfirmed(false);setPrepared(null);setMessage('')}
 const ready=/^-?\d+$/.test(offset)&&Number(offset)>=-840&&Number(offset)<=840&&/^\d{2}:\d{2}:\d{2}$/.test(clock)&&['negative','positive'].includes(commission)&&confirmed;
 async function prepare(){if(!ready||waiting)return;setWaiting(true);setMessage('');try{const file=await review(raw.id,source,{offset_minutes:Number(offset),settlement_clock:clock,negative_commission:commission==='negative'},confirmed);if(!alive.current)return;if(!/^[0-9a-f]{32}$/.test(file?.id)||file.raw_sha256!==raw.sha256||file.parser!=='ibkr-flex-source-trades-v1'||!Array.isArray(file.document?.issues)||file.document.issues.length)throw Error('来源回执未核实');setPrepared(file);setConfirmed(false);setMessage('成交来源已准备；仍须本人映射和明确确认。')}catch(error){if(alive.current)setMessage('成交来源准备未核实；请重新读取原件状态核对。'+String(error))}finally{if(alive.current)setWaiting(false)}}
 return <details aria-label="月报成交来源解释"><summary>解释这个月的成交来源</summary><p>仅准备已归档原件中的 STK EXECUTION 成交，不覆盖其余分节、不自动入账。请依据原报表填写时间和佣金含义；未知时保持空白。</p><fieldset disabled={waiting}>
  <label>原报表 UTC 偏移（分钟）<input aria-label="月报UTC偏移分钟" inputMode="numeric" value={offset} onChange={e=>edit(()=>setOffset(e.target.value))}/></label>
  <label>交收日采用的当地截止时刻<input aria-label="月报交收日截止时刻" placeholder="HH:mm:ss" value={clock} onChange={e=>edit(()=>setClock(e.target.value))}/></label>
  <label>券商佣金符号含义<select aria-label="月报佣金符号解释" value={commission} onChange={e=>edit(()=>setCommission(e.target.value))}><option value="">本人明确选择</option><option value="negative">负佣金表示费用；正佣金不按费用导入</option><option value="positive">正数表示费用；负数不按费用导入</option></select></label>
  <label><input aria-label="确认月报成交来源解释" type="checkbox" checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>本人已核对原件版本、时区、交收时刻和费用口径；仅准备候选</label><button type="button" disabled={!ready||waiting} onClick={()=>void prepare()}>准备这个月的成交来源</button>
 </fieldset>{prepared&&<><p>{prepared.name} · {prepared.document.rows.length} 条来源记录；尚未确认入账。</p>{onOpen&&<button type="button" onClick={()=>onOpen(prepared)}>在原导入流程审阅</button>}</>}{message&&<p role="status">{message}</p>}</details>
}
export function BrokerMonthSettings(channel:MonthChannel){
 const [view,setView]=useState<MonthView|null>(null),[bindings,setBindings]=useState<BrokerStatus|null>(null),[selected,setSelected]=useState(''),[query,setQuery]=useState(''),[account,setAccount]=useState(''),[period,setPeriod]=useState(previousMonth),[confirmed,setConfirmed]=useState(false),[newAttempt,setNewAttempt]=useState(false),[waiting,setWaiting]=useState(false),[reading,setReading]=useState(false),[cancelling,setCancelling]=useState(false),[message,setMessage]=useState('');
 const [auto,setAuto]=useState<BrokerAutoSettings|null>(null),[autoEnabled,setAutoEnabled]=useState(false),[autoConfirmed,setAutoConfirmed]=useState(false);
 const epoch=useRef(0),active=useRef<{request:MonthRequest;source:string}|null>(null),readActive=useRef(false),cancelActive=useRef(false);
 const [historyPage,setHistoryPage]=useState(false);
 useEffect(()=>{epoch.current++;readActive.current=false;cancelActive.current=false;setView(null);setHistoryPage(false);setBindings(null);setAuto(null);setAutoEnabled(false);setAutoConfirmed(false);setSelected('');setQuery('');setAccount('');setPeriod(previousMonth());setConfirmed(false);setNewAttempt(false);setWaiting(false);setReading(false);setCancelling(false);setMessage('');return()=>{epoch.current++;const run=active.current;active.current=null;if(run)void channel.request({action:'cancel',...run,confirmed:true}).catch(()=>{})}},[channel.scope,channel.owner]);
 const ownDraft=useJournalDraft(Boolean(query||account||waiting),false);
 const drafts=useContext(JournalDraftSnapshotContext);
 const historyBlocked=Object.entries(drafts).some(([id,state])=>id!==ownDraft&&(state.dirty||state.uncertain));
 // Latest projection of Ledger's sole registry; awaited read closures are stale.
 const latestBlocked=useRef(historyBlocked);latestBlocked.current=historyBlocked;
 function adopt(next:MonthView){validate(next,channel.owner);setView(old=>old?.source===next.source?{...next,jobs:next.jobs.map(job=>{const previous=old.jobs.find(p=>p.request.id===job.request.id);return previous&&previous.revision>job.revision?previous:job})}:next);}
 async function refresh(){if(readActive.current||active.current||cancelActive.current||reading||waiting||cancelling||historyPage&&latestBlocked.current)return;const ticket=epoch.current;readActive.current=true;setReading(true);try{const [status,reply]=await Promise.all([channel.readCredentials(),channel.request({action:'status'})]);if(ticket!==epoch.current)return;const nextBindings=validateBrokerStatus(status,channel.owner);if(view&&reply.view.source!==view.source){setView(null);setHistoryPage(false);throw Error('SOURCE_CHANGED')}if(view&&latestBlocked.current){setMessage('读取期间出现未决候选或确认草稿；当前原件与输入保持，请先核对原表单。');return}setBindings(nextBindings);adopt(reply.view);setHistoryPage(false);setMessage('')}catch{if(ticket===epoch.current)setMessage('单月状态读取未核实，请在当前身份重新读取。')}finally{if(ticket===epoch.current){readActive.current=false;setReading(false)}}}
 async function browse(older:boolean){
  if(readActive.current||active.current||cancelActive.current||reading||waiting||cancelling||latestBlocked.current||!view)return;
  if(!older){await refresh();return}
  const cursor=view.jobs.at(-1)?.request.id;if(!view.has_more||!cursor)return;
  const ticket=epoch.current,source=view.source;readActive.current=true;setReading(true);
  try{const reply=await channel.request({action:'history',cursor,source});if(ticket!==epoch.current)return;
   if(reply.view.source!==source){setView(null);setHistoryPage(false);throw Error('SOURCE_CHANGED')}
   if(latestBlocked.current){setMessage('读取期间出现未决候选或确认草稿；当前原件与输入保持，请先核对原表单。');return}
   adopt(reply.view);setHistoryPage(true);setMessage('');
  }catch{if(ticket===epoch.current)setMessage('历史页读取未核实，请在当前身份重新读取最近任务；未自动重试。')}
  finally{if(ticket===epoch.current){readActive.current=false;setReading(false)}}
 }
 const chosen=bindings?.references.find(b=>b.reference.id+':'+b.reference.version===selected&&b.state==='stored');
 const unknownSend=Boolean(view?.jobs.some(j=>j.request.account===account&&j.request.period===period&&j.request.query_id===query&&['requesting','request_unknown'].includes(j.state)));
 async function execute(action:'download'|'resume',request:MonthRequest){if(readActive.current||active.current||cancelActive.current||reading||waiting||cancelling||!view)return;const ticket=epoch.current,source=view.source;active.current={request,source};setWaiting(true);setConfirmed(false);setMessage('');try{const reply=await channel.request({action,request,source,confirmed:true});if(ticket!==epoch.current)return;adopt(reply.view);setMessage('')}catch{if(ticket===epoch.current)setMessage('请求结果未核实。请读取原任务状态；Send未知不自动重发。')}finally{if(ticket===epoch.current){active.current=null;setWaiting(false)}}}
 async function cancel(request:MonthRequest,source:string){if(readActive.current||cancelActive.current||reading||cancelling)return;const ticket=epoch.current;cancelActive.current=true;setCancelling(true);try{const reply=await channel.request({action:'cancel',request,source,confirmed:true});if(ticket!==epoch.current)return;adopt(reply.view);if(active.current?.request.id===request.id)active.current=null;setMessage('已取消后续请求；已归档原件保留。')}catch{if(ticket===epoch.current)setMessage('取消结果未核实，请读取原任务状态。')}finally{if(ticket===epoch.current){cancelActive.current=false;setCancelling(false)}}}
 async function autoSettings(save:boolean){
  if(reading||waiting||cancelling||save&&(!auto||!autoConfirmed))return;
  const config=save?(autoEnabled?chosen&&{enabled:true,account,query_id:query,credential:chosen.reference}:auto?.config&&{...auto.config,enabled:false}):null;
  if(save&&!config)return;const ticket=epoch.current;setReading(true);setAutoConfirmed(false);
  try{const [reply,credentials]=await Promise.all([channel.request(save?{action:'auto_save',revision:auto!.revision,config:config!,confirmed:true}:{action:'auto_status'}),save?Promise.resolve(null):channel.readCredentials()]);
   if(ticket!==epoch.current)return;const a=reply.auto;if(!a||!Number.isSafeInteger(a.revision)||a.revision<0||a.config&&a.config.credential.owner!==channel.owner)throw Error('AUTO_INVALID');
   if(credentials)setBindings(validateBrokerStatus(credentials,channel.owner));
   if(!save&&a.config){setAccount(a.config.account);setQuery(a.config.query_id);setSelected(a.config.credential.id+':'+a.config.credential.version);setConfirmed(false);}
   adopt(reply.view);setAuto(a);setAutoEnabled(a.config?.enabled===true);setMessage('');
  }catch{if(ticket===epoch.current)setMessage('自动下载设置未保存。启用前请先用同一Token、账户和Query成功下载并核对一份完整报表，再重新读取设置。')}finally{if(ticket===epoch.current)setReading(false)}
 }
 function edit(run:()=>void){run();setConfirmed(false);setAutoConfirmed(false);setNewAttempt(false)}
 return <details className="broker-month-settings workspace-form-layout" open={channel.defaultOpen||undefined} aria-label="IBKR手动单月归档"><summary>下载月报</summary><section className="broker-settings-card broker-month-download workspace-form-layout" aria-label="月报下载配置"><header><h3>选择账户与月份</h3>
  </header>
  <button type="button" disabled={reading||waiting||cancelling} onClick={()=>void refresh()}>读取连接配置</button>
  <fieldset disabled={waiting||reading}><WorkspaceFormSection title="报表信息">
   <label>访问令牌<select aria-label="单月Token引用" value={selected} onChange={e=>edit(()=>setSelected(e.target.value))}><option value="">选择已保存的令牌</option>{bindings?.references.filter(b=>b.state==='stored').map(b=><option key={b.reference.id+':'+b.reference.version} value={b.reference.id+':'+b.reference.version}>版本{b.reference.version} · {b.reference.id.slice(0,8)}</option>)}</select></label>
   <label>Query ID<input aria-label="单月Query ID" value={query} onChange={e=>edit(()=>setQuery(e.target.value))}/></label>
   <label>券商账户<input aria-label="单月券商账户" value={account} onChange={e=>edit(()=>setAccount(e.target.value))}/></label>
   <label>报表月份<input aria-label="单月月份" type="month" max={previousMonth()} value={period} onChange={e=>edit(()=>setPeriod(e.target.value))}/></label>
   </WorkspaceFormSection>{unknownSend&&<label className="broker-consent"><input aria-label="确认未知Send后的新尝试" type="checkbox" checked={newAttempt} onChange={e=>setNewAttempt(e.target.checked)}/>此前同月Send结果未知；本人已核对服务器可能仍在生成，这次明确建立新尝试</label>}
   <label className="broker-consent"><input aria-label="确认单月请求" type="checkbox" checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>确认账户、查询编号与月份，向盈透请求此月报</label>
   <button className="form-primary" type="button" disabled={!view||!chosen||!confirmed||unknownSend&&!newAttempt||!/^[0-9]{1,64}$/.test(query)||!/^[A-Za-z0-9_-]{1,128}$/.test(account)||!/^\d{4}-\d{2}$/.test(period)||period>previousMonth()} onClick={()=>chosen&&void execute('download',{id:crypto.randomUUID().replaceAll('-',''),account,period,query_id:query,credential:chosen.reference,requested_ms:Date.now()})}>下载这个单月</button>
  </fieldset></section>
  <section aria-label="盈透自动月度下载" className="broker-settings-card workspace-form-layout"><header><h3>自动更新月报</h3></header><p>每月6—10日10:00、22:00（北京时间）检查上月报表。App关闭或资产锁定时，待下次打开并解锁后补跑。</p><button type="button" disabled={reading||waiting||cancelling} onClick={()=>void autoSettings(false)}>读取自动下载设置</button>
  {auto&&<><BrokerAutoStatus settings={auto} view={view}/><p>{auto.config?.enabled?'已启用':'未启用'}{auto.config?` · 账户 ${maskAccount(auto.config.account)} · Query ${auto.config.query_id}`:''}</p>{auto.last_slot&&<p>最近检查时段：{new Date(auto.last_slot).toLocaleString('zh-CN',{timeZone:'Asia/Shanghai'})}（北京时间）</p>}<label><input type="checkbox" aria-label="启用盈透自动月度下载" disabled={reading||waiting} checked={autoEnabled} onChange={e=>{setAutoEnabled(e.target.checked);setAutoConfirmed(false)}}/>启用自动月度下载</label><label><input type="checkbox" aria-label="确认自动下载配置" checked={autoConfirmed} disabled={reading||waiting} onChange={e=>setAutoConfirmed(e.target.checked)}/>{autoEnabled?'确认按以上账户自动下载月报':'确认关闭自动下载'}</label><button className="form-primary" type="button" disabled={reading||waiting||cancelling||!autoConfirmed||(autoEnabled?(!chosen||!/^[0-9]{1,64}$/.test(query)||!/^[A-Za-z0-9_-]{1,128}$/.test(account)):!auto.config)} onClick={()=>void autoSettings(true)}>保存自动下载设置</button></>}
  </section>
  {waiting&&active.current&&<button type="button" disabled={reading||cancelling} onClick={()=>active.current&&void cancel(active.current.request,active.current.source)}>取消本次单月请求</button>}
  {view?.jobs.map(job=><section key={job.request.id} aria-label={'单月任务 '+job.request.id}><h4>{job.request.period} · {maskAccount(job.request.account)}</h4><p>{states[job.state]}</p>{job.state==='failed'&&<p aria-label="单月失败原因与处理建议">{monthFailureGuidance(job.failure)}</p>}{job.reference&&['generating','get_unknown'].includes(job.state)&&<p>报表生成中，可继续下载。</p>}{['generating','get_unknown'].includes(job.state)&&<button type="button" disabled={reading||waiting||cancelling} onClick={()=>void execute('resume',job.request)}>续取这个单月</button>}{['prepared','requesting','request_unknown','generating','get_unknown'].includes(job.state)&&<button type="button" disabled={reading||cancelling} onClick={()=>void cancel(job.request,view.source)}>取消这个单月</button>}{job.raw_id&&view.raw.filter(r=>r.id===job.raw_id).map(raw=><div key={raw.id}>{!raw.envelope_accepted&&<p role="alert">报表账户或月份不匹配，已隔离。</p>}{channel.reviewTrades&&raw.envelope_accepted&&raw.format==='flex_xml'&&<MonthTradeSource key={raw.id+':'+view.source} raw={raw} source={view.source} review={channel.reviewTrades} onOpen={channel.onOpenSource}/>}</div>)}</section>)}
  {channel.readParsed&&channel.rebuildParsed&&view?.raw.filter(raw=>raw.envelope_accepted&&raw.format==='flex_xml').map(raw=><BrokerMonthParsedSource key={channel.scope+':'+raw.id+':'+view.source} raw={raw} source={view.source} read={channel.readParsed!} rebuild={channel.rebuildParsed!} economic={channel.economic} dividend={channel.dividend}/>)}
  {view?.has_more&&<><p>{historyPage?'本页最多100项任务，仍有更早记录。':'这里只展示最近100项任务，不代表全部历史。'}</p><button type="button" disabled={reading||waiting||cancelling||historyBlocked} onClick={()=>void browse(true)}>查看更早月档</button></>}
  {historyPage&&<button type="button" disabled={reading||waiting||cancelling||historyBlocked} onClick={()=>void browse(false)}>返回最近月档</button>}
  {view&&historyBlocked&&<p role="status">存在未决候选或确认草稿，请先核对原表单再翻页；当前原件与输入保持。</p>}{message&&<p role="status">{message}</p>}
 </details>
}
