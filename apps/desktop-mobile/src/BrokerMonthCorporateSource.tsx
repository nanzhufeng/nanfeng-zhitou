import {useState} from 'react';
import type {ParsedMonthSource} from './BrokerMonthParsedSource';
import type {MonthEconomicChannel} from './BrokerMonthEconomicSource';
import {CorporateSourceBodyDetails,type CorporateSourcePreview,type CorporateSourceFrozen} from './CorporateSourcePanel';
import {CorporateApplicationPanel} from './CorporateApplicationPanel';
import type {LedgerResponse} from './Ledger';
import {useJournalDraft} from './JournalDraftState';
type Row={stable_id:string;external_id:string|null;account:string;conid:string;symbol:string;asset_category:string;source_type:string;date_time_text:string;currency:string;quantity:string|null;amount:string|null;proceeds:string|null;value:string|null;description:string};
type Reply=LedgerResponse&{corporate_source_preview?:CorporateSourcePreview;corporate_source_frozen?:CorporateSourceFrozen};
const SOURCE='ibkr-flex-corporate-source-v1';
const decimalText=(s:unknown)=>{if(typeof s!=='string'||!/^\d+(\.\d+)?$/.test(s))return null;const [a,b='']=s.split('.');const f=b.replace(/0+$/,'');return a.replace(/^0+(?=\d)/,'')+(f?'.'+f:'')};
export function BrokerMonthCorporateSource({parsed,channel}:{parsed:ParsedMonthSource;channel:MonthEconomicChannel}){
 const rows=parsed.source.corporate_actions.filter((r):r is Row=>!!r&&typeof r==='object'&&'stable_id'in r&&typeof r.stable_id==='string');
 const [stable,setStable]=useState(rows[0]?.stable_id??''),[account,setAccount]=useState(''),[listing,setListing]=useState(''),[numerator,setNumerator]=useState(''),[denominator,setDenominator]=useState(''),[offset,setOffset]=useState(''),[order,setOrder]=useState(''),[evidence,setEvidence]=useState(''),[reviewed,setReviewed]=useState(false),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[unknown,setUnknown]=useState(false),[preview,setPreview]=useState<CorporateSourcePreview|null>(null),[saved,setSaved]=useState<CorporateSourceFrozen|null>(null),[message,setMessage]=useState('');
 const [groupId,setGroupId]=useState(''),[legIds,setLegIds]=useState<string[]>([]);
 const [successor,setSuccessor]=useState(''),[successorConid,setSuccessorConid]=useState('');
 const row=rows.find(r=>r.stable_id===stable),supported=row&&['FS','RS','SD','SO'].includes(row.source_type);
 useJournalDraft(Boolean(groupId||legIds.length||account||listing||numerator||denominator||evidence||preview)&&!saved,unknown);
 const clear=()=>{setPreview(null);setSaved(null);setConfirmed(false);setReviewed(false)};
 function verify(p:CorporateSourcePreview){
  const binding=JSON.parse(p.body.input.reason);
  const event=p.body.events[0];
  if(!event||event.issues.length!==0||!event.observation||event.event.kind!==(row?.source_type==='FS'?'split':row?.source_type==='RS'?'reverse_split':row?.source_type==='SD'?'stock_dividend':'spin_off')||decimalText(event.event.terms.ratio_numerator)!==decimalText(numerator)||decimalText(event.event.terms.ratio_denominator)!==decimalText(denominator)||event.event.order!==Number(order))throw Error('规范公司行为条款回执与本次来源审阅不一致');
  if(!/^[a-f0-9]{32}$/.test(p.token)||p.body.context.id!==p.token||!('owner' in p.body.context)||p.body.context.owner!==channel.owner||decimalText(binding.ratio_numerator)!==decimalText(numerator)||decimalText(binding.ratio_denominator)!==decimalText(denominator))throw Error('公司行为来源身份或比率回执无效');
  if(p.body.input.source!==SOURCE||p.body.context.listing!==listing||binding.raw_id!==parsed.raw_id||binding.raw_sha256!==parsed.raw_sha256||binding.parser_version!==parsed.parser_version||binding.parsed_sha256!==parsed.parsed_sha256||binding.stable_id!==stable||binding.account!==account||binding.listing!==listing||binding.conid!==row?.conid||binding.offset_minutes!==Number(offset)||binding.order!==Number(order)||binding.evidence!==evidence||binding.terms_reviewed!==true||p.body.events.length!==1||p.body.events[0].event.event_key!==(groupId?'reviewed:'+groupId:stable)||(binding.group_id??null)!==(groupId||null)||JSON.stringify(binding.source_leg_ids??[])!==JSON.stringify([...legIds].sort())||(binding.successor_listing??null)!==(row?.source_type==='SO'?successor:null)||(binding.successor_conid??null)!==(row?.source_type==='SO'?successorConid:null)||(row?.source_type==='SO'&&event.event.terms.successor_instrument!==channel.securities.find(s=>s.listing===successor)?.instrument))throw Error('公司行为来源回执与本次审阅不一致');
 }
 async function run(action:'prepare'|'finish'|'read'){
  if(busy||!row)return;setBusy(true);setConfirmed(false);setMessage('');
  try{
   if(action==='prepare'){
    if(unknown||!supported||!reviewed||!account||!listing||!numerator||!denominator||offset===''||order===''||!evidence)return;
    const reason=JSON.stringify({raw_id:parsed.raw_id,raw_sha256:parsed.raw_sha256,parser_version:parsed.parser_version,parsed_sha256:parsed.parsed_sha256,stable_id:stable,group_id:groupId||null,source_leg_ids:[...legIds].sort(),successor_listing:row.source_type==='SO'?successor:null,successor_conid:row.source_type==='SO'?successorConid:null,account,listing,conid:row.conid,offset_minutes:Number(offset),order:Number(order),ratio_numerator:numerator,ratio_denominator:denominator,terms_reviewed:true,evidence});
    const result=await channel.request({action:'corporate_source_prepare',input:{listing,source:SOURCE,source_namespace:'',version:'',from_ms:0,to_ms:0,coverage:'partial',raw:[],reason}}) as Reply;
    if(!result.corporate_source_preview)throw Error('缺少原来源预览');verify(result.corporate_source_preview);setPreview(result.corporate_source_preview);setSaved(null);
   }else{
    if(!preview||action==='finish'&&(!confirmed||unknown))return;
    if(action==='finish')setUnknown(true);
    const result=await channel.request(action==='finish'?{action:'corporate_source_finish',token:preview.token,publish:true,confirmed:true}:{action:'corporate_source_read',id:preview.token}) as Reply;
    const frozen=result.corporate_source_frozen;
    if(!frozen||frozen.body.context.id!==preview.token||JSON.stringify(frozen.body)!==JSON.stringify(preview.body))throw Error('原来源归档回执尚未核实');
    setSaved(frozen);setUnknown(false);setMessage('原来源已归档；尚未应用公司行为，请在原应用审阅中明确确认。');
   }
  }catch{setMessage(action==='prepare'?'来源映射或必要条款未核实，未生成可确认预览。':'来源归档结果未核实；仅查询原令牌回执，不重复确认。');}finally{setBusy(false)}
 }
 return <details aria-label="本月公司行为来源审阅"><summary>公司行为来源与原应用审阅</summary>
  <p style={{overflowWrap:'anywhere'}}>月报原件摘要 {parsed.raw_sha256} · 解析版本 {parsed.parser_version}。候选条款档案是独立审阅材料，其正文摘要不代替月报原件摘要；原件保持不变。</p>
  <p>FS 拆股、RS 并股、SD 股票股息及明确单后继 SO 分拆走原领域支持链；相关数量原样展示，不得从相关数量或描述推算比率。其它类型、缺值及相关非零现金待补，不自动改账。</p>
  <fieldset disabled={busy||unknown||Boolean(preview)}>
   <label>来源记录<select aria-label="公司行为来源记录" value={stable} onChange={e=>{setStable(e.target.value);setGroupId('');setLegIds([]);setSuccessor('');setSuccessorConid('');clear()}}>{rows.map(r=><option key={r.stable_id} value={r.stable_id}>{r.source_type} · {r.symbol} · {r.external_id??r.stable_id}</option>)}</select></label>
   {row&&<p>类型 {row.source_type} · Conid {row.conid} · 原币 {row.currency} · 原数量 {row.quantity??'缺失'} · 原时间 {row.date_time_text}<br/>{row.description}</p>}
   <p>同日相关多腿必须逐项选择并填写稳定发行人事件标识；各腿属于同一事件、证券、币种和时点，由本人结合条款证据核对。整体比率只填写一次，不能逐腿重复应用。</p>
   <label>发行人经济事件标识（多腿必填）<input aria-label="公司行为来源事件分组" maxLength={96} value={groupId} onChange={e=>{setGroupId(e.target.value);clear()}}/></label>
   <div aria-label="公司行为来源分组腿">{rows.map(r=><label key={r.stable_id}><input type="checkbox" aria-label={'选择公司行为来源腿 '+r.stable_id} checked={legIds.includes(r.stable_id)} onChange={e=>{setLegIds(ids=>e.target.checked?[...ids,r.stable_id]:ids.filter(id=>id!==r.stable_id));clear()}}/>{r.external_id??r.stable_id} · {r.source_type} · {r.account} · {r.conid} · {r.currency} · {r.date_time_text} · 相关数量 {r.quantity??'缺失'}</label>)}</div>
   <label>本人原账户<select aria-label="公司行为来源账户" value={account} onChange={e=>{setAccount(e.target.value);clear()}}><option value="">请选择已由原来源确认的账户</option>{channel.accounts.filter(a=>a.currency===row?.currency).map(a=><option key={a.id} value={a.id}>{a.label}</option>)}</select></label>
   <label>Conid 对应稳定证券<select aria-label="公司行为来源证券" value={listing} onChange={e=>{setListing(e.target.value);clear()}}><option value="">请选择并核对证券对应证据</option>{channel.securities.filter(s=>s.currency===row?.currency&&s.symbol===row?.symbol).map(s=><option key={s.listing} value={s.listing}>{s.symbol} · {s.venue}</option>)}</select></label>
   {row?.source_type==='SO'&&<><label>明确后继证券<select aria-label="公司行为来源后继证券" value={successor} onChange={e=>{setSuccessor(e.target.value);clear()}}><option value="">核对后继稳定listing</option>{channel.securities.filter(s=>s.currency===row.currency&&s.listing!==listing).map(s=><option key={s.listing} value={s.listing}>{s.symbol} · {s.venue}</option>)}</select></label><label>后继来源 Conid<input aria-label="公司行为来源后继Conid" value={successorConid} onChange={e=>{setSuccessorConid(e.target.value);clear()}}/></label></>}
   <label>{row?.source_type==='SO'?'后继单位':'新总单位（含原单位）'}<input aria-label="公司行为比率分子" inputMode="decimal" value={numerator} onChange={e=>setNumerator(e.target.value)}/></label>
   <label>原单位<input aria-label="公司行为比率分母" inputMode="decimal" value={denominator} onChange={e=>setDenominator(e.target.value)}/></label>
   <label>原时间 UTC 偏移（分钟）<input aria-label="公司行为来源UTC偏移" value={offset} onChange={e=>setOffset(e.target.value)}/></label>
   <label>明确同刻顺序<input aria-label="公司行为来源同刻顺序" value={order} onChange={e=>setOrder(e.target.value)}/></label>
   <label>账户／Conid 对应与比率来源证据<input aria-label="公司行为来源映射与比率证据" maxLength={160} value={evidence} onChange={e=>setEvidence(e.target.value)}/></label>
   <label><input type="checkbox" checked={reviewed} onChange={e=>setReviewed(e.target.checked)}/>本人已逐项核对来源映射、类型、时间、顺序与有证据的比率</label>
  </fieldset>
  <button type="button" disabled={busy||unknown||!supported||!reviewed||!account||!listing||!numerator||!denominator||offset===''||order===''||!evidence} onClick={()=>void run('prepare')}>预览原公司行为来源候选</button>
  {preview&&<><CorporateSourceBodyDetails body={preview.body}/><label><input type="checkbox" disabled={busy||unknown||Boolean(saved)} checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>本人确认仅归档此来源；正式应用仍须独立审阅</label><button type="button" disabled={busy||unknown||!confirmed||Boolean(saved)} onClick={()=>void run('finish')}>确认原公司行为来源</button><button type="button" disabled={busy} onClick={()=>void run('read')}>读取原来源归档回执</button></>}
  {saved&&<CorporateApplicationPanel archive={saved} readonly={false} request={async operation=>await channel.request(operation) as LedgerResponse}/>}
  {message&&<p role="status">{message}</p>}
 </details>;
}
