import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceIcon} from './WorkspaceIcon';
import './broker-connection-settings.css';
import type {MonthDividendChannel} from './BrokerMonthDividendSource';
import {BrokerPdfArchive,type PdfChannel} from './BrokerPdfArchive';
import {createContext,useContext,useEffect,useRef,useState} from 'react';
import {useJournalDraft} from './JournalDraftState';
import {BrokerMonthSettings,type MonthCommand,type MonthReply,type MonthSourceReviewer} from './BrokerMonthSettings';
import type {FileSummary} from './FileFlow';
import type {MonthParsedReader,MonthParsedRebuilder} from './BrokerMonthParsedSource';
import type {MonthEconomicChannel} from './BrokerMonthEconomicSource';
export type BrokerReference={owner:string;id:string;version:number};
type Binding={reference:BrokerReference;state:'pending'|'stored'|'deleting'|'deleted'};
export type BrokerStatus={revision:number;references:Binding[];configured:boolean|null};
export type BrokerCommand={action:'status';reference:BrokerReference|null}|{action:'set';reference:BrokerReference;secret:string;confirmed:boolean}|{action:'delete';reference:BrokerReference;confirmed:boolean};
export const BrokerCredentialsContext=createContext<{scope:string;owner:string;request:(command:BrokerCommand)=>Promise<BrokerStatus>;month?:(command:MonthCommand)=>Promise<MonthReply>}|undefined>(undefined);
export function validateBrokerStatus(value:BrokerStatus,owner:string){
 if(!Number.isSafeInteger(value?.revision)||value.revision<0||!Array.isArray(value.references)||value.references.length>32||![true,false,null].includes(value.configured))throw Error('BROKER_RECEIPT_INVALID');
 const keys=new Set<string>();for(const item of value.references){const r=item.reference,key=r?.id+':'+r?.version;if(r?.owner!==owner||! /^[0-9a-f]{32}$/.test(r?.id)||!Number.isSafeInteger(r?.version)||r.version<1||r.version>4294967295||keys.has(key)||!['pending','stored','deleting','deleted'].includes(item.state))throw Error('BROKER_RECEIPT_INVALID');keys.add(key)}return value;
}
export type BrokerMonthChannels={reviewTrades?:MonthSourceReviewer;onOpenSource?:(file:FileSummary)=>void;readParsed?:MonthParsedReader;rebuildParsed?:MonthParsedRebuilder;economic?:MonthEconomicChannel;dividend?:MonthDividendChannel;pdf?:PdfChannel};
// The normal Ledger mounts this once across settings/assets. This adapter only
// reads credential references; Token secret management belongs to settings.
export function BrokerMonthWorkspace({reviewTrades,onOpenSource,readParsed,rebuildParsed,economic,dividend}:BrokerMonthChannels={}){
 const channel=useContext(BrokerCredentialsContext);
 return channel?.month?<BrokerMonthSettings scope={channel.scope} owner={channel.owner} request={channel.month} readCredentials={()=>channel.request({action:'status',reference:null})} reviewTrades={reviewTrades} onOpenSource={onOpenSource} readParsed={readParsed} rebuildParsed={rebuildParsed} economic={economic} dividend={dividend}/>:null;
}
export function BrokerTokenSettings({reviewTrades,onOpenSource,readParsed,rebuildParsed,economic,dividend,pdf,includeMonth=true,embedded=false}:BrokerMonthChannels&{includeMonth?:boolean;embedded?:boolean}={}){
 const channel=useContext(BrokerCredentialsContext);const [status,setStatus]=useState<BrokerStatus|null>(null),[secret,setSecret]=useState(''),[visible,setVisible]=useState(false),[selected,setSelected]=useState(''),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[pending,setPending]=useState<BrokerReference|null>(null),[needsRead,setNeedsRead]=useState(false),[message,setMessage]=useState('');
 const generation=useRef(0);useEffect(()=>{generation.current++;setStatus(null);setSecret('');setVisible(false);setSelected('');setConfirmed(false);setBusy(false);setPending(null);setNeedsRead(false);setMessage('');return()=>{generation.current++}},[channel?.scope]);
 useJournalDraft(Boolean(secret||pending),Boolean(pending));
 if(!channel)return null;
 const chosen=status?.references.find(b=>b.reference.id+':'+b.reference.version===selected);
 async function request(command:BrokerCommand){
  if(!channel||busy)return;const ticket=++generation.current;setBusy(true);setMessage('');
  if(command.action!=='status'){setPending(command.reference);setConfirmed(false);setNeedsRead(true)}
  try{let result:BrokerStatus;
   if(command.action==='status'){
    result=validateBrokerStatus(await channel.request({action:'status',reference:null}),channel.owner);if(ticket!==generation.current)return;
    if(command.reference){const exists=result.references.some(r=>r.reference.id===command.reference!.id&&r.reference.version===command.reference!.version);
     if(!exists){setStatus(result);setPending(null);setSelected('');setConfirmed(false);setNeedsRead(false);setMessage('当前身份完整引用列表未找到本次引用；未确认保存或删除，没有自动重提。');return;}
     result=validateBrokerStatus(await channel.request(command),channel.owner);
    }
   }else result=validateBrokerStatus(await channel.request(command),channel.owner);
   if(ticket!==generation.current)return;
   const reference=command.reference;const row=reference?result.references.find(r=>r.reference.id===reference.id&&r.reference.version===reference.version):result.references.filter(r=>r.state!=='deleted').at(-1);
   if(reference&&(!row||command.action==='set'&&(row.state!=='stored'||result.configured!==true)||command.action==='delete'&&(row.state!=='deleted'||result.configured!==false)))throw Error('BROKER_RECEIPT_MISMATCH');
   setStatus(result);setNeedsRead(false);
   if(row){setSelected(row.reference.id+':'+row.reference.version);setPending(row.state==='pending'||row.state==='deleting'?row.reference:null)}else{setSelected('');setPending(null)}
   setConfirmed(false);setMessage('');
  }catch{if(ticket===generation.current)setMessage('未能确认令牌状态。请点击“读取令牌状态”核对后重试。')}
  finally{if(ticket===generation.current)setBusy(false)}
 }
 function save(){if(!channel||!status||!secret||!confirmed||busy)return;const reference=pending??{owner:channel.owner,id:crypto.randomUUID().replaceAll('-',''),version:1};const input=secret;setSecret('');setVisible(false);setConfirmed(false);setPending(reference);setSelected(reference.id+':'+reference.version);void request({action:'set',reference,secret:input,confirmed:true})}
 const Surface=embedded?'section':'details';
 return <Surface className="broker-token-settings workspace-form-layout" aria-label="IBKR Token 安全设置">{!embedded&&<summary>盈透访问令牌</summary>}
  <section className="broker-connection-overview" aria-label="令牌状态">
   <div className="broker-status-icon" aria-hidden="true">IB</div><div className="broker-status-copy"><h2>盈透证券</h2><p>{!status?'读取本机令牌，开始配置连接':chosen?.state==='stored'?'令牌已保存 · 等待报表连接验证':chosen?.state==='pending'?'本次保存结果待核对':chosen?.state==='deleting'?'本次删除结果待核对':status.references.some(r=>r.state==='stored')?'请选择已保存的令牌':'尚未保存访问令牌'}</p></div>
   <button type="button" disabled={busy} onClick={()=>void request({action:'status',reference:pending??chosen?.reference??null})}>{busy?'读取中…':'读取令牌状态'}</button>
  </section>
  {status&&<section className="broker-settings-card" aria-label="访问令牌配置"><header><h3>访问令牌</h3><p>填写 Flex Web Service Token，仅保存在这台设备。</p></header>
   <WorkspaceFormSection title="令牌配置"><label>已保存的令牌<select aria-label="IBKR Token版本" disabled={busy||Boolean(pending)||Boolean(secret)} value={selected} onChange={e=>{setSelected(e.target.value);setConfirmed(false);setMessage('')}}><option value="">未选择</option>{status.references.map(b=><option key={b.reference.id+':'+b.reference.version} value={b.reference.id+':'+b.reference.version}>{b.reference.id.slice(0,8)} · {{pending:'待核对',stored:'已保存',deleting:'删除待核对',deleted:'已删除'}[b.state]}</option>)}</select></label>
   <label>新令牌<span className="broker-token-secret"><WorkspaceIcon name="key"/><input aria-label="IBKR Token" type={visible?'text':'password'} autoComplete="off" spellCheck={false} placeholder="输入 Flex Token" disabled={busy} value={secret} onChange={e=>{setSecret(e.target.value);setConfirmed(false)}}/><button type="button" aria-label={visible?'隐藏盈透令牌':'显示盈透令牌'} title={visible?'隐藏盈透令牌':'显示盈透令牌'} aria-pressed={visible} disabled={busy} onClick={()=>setVisible(value=>!value)}><WorkspaceIcon name="eye"/></button></span></label>
   </WorkspaceFormSection>
   {pending&&<p className="broker-inline-note">上次操作结果待核对。请先读取状态，再继续处理同一令牌。</p>}
   <label className="broker-consent"><input aria-label="确认IBKR密钥操作" type="checkbox" disabled={busy} checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>确认保存或删除所选令牌</label>
   <WorkspaceFormActions><button className="form-primary" type="button" disabled={busy||needsRead||!confirmed||!secret||chosen?.state==='deleting'} onClick={save}>{pending?'核对并保存同一令牌引用':'保存新令牌版本'}</button>
   <button className="form-danger" type="button" disabled={busy||needsRead||!confirmed||!chosen||chosen.state==='deleted'||Boolean(secret)} onClick={()=>chosen&&void request({action:'delete',reference:chosen.reference,confirmed:true})}>删除选定令牌版本</button></WorkspaceFormActions>
  </section>}
  <p className="broker-inline-note">令牌保存后，前往资产 → 盈透 → 更新报表完成首次下载。</p>
  {message&&<p role="status" className="broker-feedback">{message}</p>}
  {includeMonth&&<BrokerMonthWorkspace reviewTrades={reviewTrades} onOpenSource={onOpenSource} readParsed={readParsed} rebuildParsed={rebuildParsed} economic={economic} dividend={dividend}/>}
 {pdf&&<BrokerPdfArchive {...pdf}/>}
 </Surface>;
}
