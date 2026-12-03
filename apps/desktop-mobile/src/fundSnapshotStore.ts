import type {LedgerResponse} from './Ledger';
import {fundOriginalResult} from './fundOriginalResult';
import {validateSnapshot,type FundSnapshot} from './fundSnapshot';
export type SnapshotRequest=(operation:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;
export type SavedFundSnapshot={snapshot:FundSnapshot;id:string;profile:string;account:string;collected:number;sha256:string};
// Proofs exist only for documents this reader cryptographically verified in this process.
// The caller owns grant lifetime; copied or mutated display objects never count as proofs.
const verifiedOriginals=new WeakMap<SavedFundSnapshot,{owner:string|undefined;account:string;profile:string;id:string;sha256:string;content:string}>();
export const snapshotLabel='基金截图资产·';
export async function sha256(raw:Uint8Array){return Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',new Uint8Array(raw)))).map(n=>n.toString(16).padStart(2,'0')).join('')}
export async function verifySnapshotEvidence(snapshot:FundSnapshot){for(const source of snapshot.sources){if(!source.image)continue;const raw=Uint8Array.from(atob(source.image.split(',')[1]),c=>c.charCodeAt(0));if(await sha256(raw)!==source.sha256)throw Error('截图原件与来源指纹不一致')}}
export async function readFundSnapshots(request:SnapshotRequest,previous:SavedFundSnapshot[]=[]):Promise<SavedFundSnapshot[]>{
 const view=(await request({action:'fund_view'}))?.fund_view;if(!view)throw Error('基金账户读取失败');
 if(view.accounts.length>32)throw Error('账户过多，请按账户读取截图记录');
 // Archived originals are immutable. An incomplete read is not evidence of deletion.
 // Explicitly disabled accounts may disappear from the current display.
 for(const prior of previous){const entry=view.accounts.find(v=>v.account.id===prior.account);if(!entry||entry.profile.id!==prior.profile)throw Error('基金账户清单不完整，已保留上次资产，请重新读取');}
 const saved:SavedFundSnapshot[]=[];
 const priorById=new Map(previous.map(prior=>[JSON.stringify([prior.account,prior.profile,prior.id]),prior]));
 for(const {account,profile} of view.accounts){
  if(!profile.enabled)continue;
  let offset=0;
  for(let page=0;page<20;page++){
   const rows=(await request({action:'fund_originals',profile_id:profile.id,offset}))?.fund_originals;
   if(!rows)throw Error('截图来源清单读取失败');
   for(const row of rows.rows.filter(r=>r.label.startsWith(snapshotLabel))){
    const prior=priorById.get(JSON.stringify([account.id,profile.id,row.id])),proof=prior&&verifiedOriginals.get(prior);
    if(prior&&proof&&proof.owner===account.owner&&proof.account===account.id&&proof.profile===profile.id&&proof.id===row.id&&proof.sha256===row.sha256&&prior.sha256===row.sha256&&prior.snapshot.channel===account.label&&JSON.stringify(prior.snapshot)===proof.content){
     const reused={...prior,collected:row.collected_ms};verifiedOriginals.set(reused,proof);saved.push(reused);continue;
    }
    const reply=await request({action:'fund_original_candidate',profile_id:profile.id,original_id:row.id});
    const original=reply&&fundOriginalResult(reply);const raw=original?.document;
    if(!original||original.id!==row.id||original.document_sha256!==row.sha256||!Array.isArray(raw)||raw.length>1048576||raw.some(x=>!Number.isInteger(x)||x<0||x>255))throw Error('截图原件回读不一致');
    const scope=original.scope as {account_reference?:string;owner?:string}|undefined;
    if(scope?.account_reference!==account.id||account.owner&&scope.owner!==account.owner||await sha256(new Uint8Array(raw))!==row.sha256)throw Error('截图账户或指纹不一致');
    const snapshot=validateSnapshot(JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(new Uint8Array(raw))));await verifySnapshotEvidence(snapshot);if(snapshot.channel!==account.label)throw Error('截图渠道与账户不一致');
    const verified={snapshot,id:row.id,profile:profile.id,account:account.id,collected:row.collected_ms,sha256:row.sha256};
    verifiedOriginals.set(verified,{owner:account.owner,account:account.id,profile:profile.id,id:row.id,sha256:row.sha256,content:JSON.stringify(snapshot)});saved.push(verified);
   }
   if(rows.next_offset===null)break;if(rows.next_offset<=offset||page===19)throw Error('截图历史未完整读取');offset=rows.next_offset;
  }
 }
 for(const prior of previous){const entry=view.accounts.find(v=>v.account.id===prior.account)!;if(entry.profile.enabled&&!saved.some(s=>s.id===prior.id&&s.account===prior.account&&s.sha256===prior.sha256))throw Error('基金截图记录未完整读取，已保留上次资产，请重新读取');}
 return saved.sort((a,b)=>a.snapshot.asOf.localeCompare(b.snapshot.asOf)||a.collected-b.collected||a.id.localeCompare(b.id));
}
export function currentFundSnapshots(all:SavedFundSnapshot[]){const map=new Map<string,SavedFundSnapshot>();for(const s of all){const old=map.get(s.account);if(!old||s.snapshot.asOf>old.snapshot.asOf||s.snapshot.asOf===old.snapshot.asOf&&s.collected>old.collected)map.set(s.account,s)}return [...map.values()];}
/** The existing encrypted account-original writer owns storage, backup and identity checks. */
export async function saveFundSnapshots(request:SnapshotRequest,snapshots:FundSnapshot[],existing:SavedFundSnapshot[],onProgress:(saved:SavedFundSnapshot)=>void){
 let view=(await request({action:'fund_view'}))?.fund_view;if(!view)throw Error('基金账户读取失败');
 for(const snapshot of snapshots){
  validateSnapshot(snapshot);await verifySnapshotEvidence(snapshot);const raw=new TextEncoder().encode(JSON.stringify(snapshot));if(raw.length>1048576)throw Error('单个渠道截图资料超过1MiB，请分批校准');const hash=await sha256(raw);
  if(existing.some(s=>s.sha256===hash&&s.snapshot.channel===snapshot.channel))continue;
  let matches=view.accounts.filter(a=>a.account.label===snapshot.channel);if(matches.length>1)throw Error('存在同名独立账户，请先在平台管理中明确区分');
  if(!matches.length){
   const direct:Record<string,string>={'南方直销':'southern','建信直销':'ccb','华安直销':'huaan','景顺长城直销':'invesco_great_wall','广发直销':'gf'};
   const platform=direct[snapshot.channel];let operation:Record<string,unknown>;
   if(platform)operation={action:'fund_account_configure',platform,account_id:null,label:snapshot.channel,enabled:true,reason:'本人截图资产与后续校准',confirmed:true};
   else{const institution=view.institutions?.find(i=>i.label===snapshot.channel&&i.kind==='sales_channel');operation=institution?{action:'fund_account_configure',platform:'institution_'+institution.id,account_id:null,label:snapshot.channel,enabled:true,reason:'本人截图资产与后续校准',confirmed:true}:{action:'fund_institution_account_configure',platform:'institution_'+crypto.randomUUID().replaceAll('-',''),institution:{label:snapshot.channel,kind:'sales_channel'},label:snapshot.channel,enabled:true,reason:'本人截图资产与后续校准',confirmed:true};}
   await request(operation);view=(await request({action:'fund_view'}))?.fund_view;if(!view)throw Error('账户保存结果待核对，请重新读取');matches=view.accounts.filter(a=>a.account.label===snapshot.channel);
  }
  if(matches.length!==1||!matches[0].profile.enabled)throw Error('截图账户未启用或归属不唯一');
  const {account,profile}=matches[0];const scopeReply=await request({action:'fund_account_original_scope',profile_id:profile.id});const scope=(scopeReply as LedgerResponse&{fund_account_original_scope?:{account_reference:string;owner:string}})?.fund_account_original_scope;
  if(!scope||scope.account_reference!==account.id)throw Error('截图账户授权未取得');
  const original={id:crypto.randomUUID().replaceAll('-',''),scope,canonical_source:{archive:snapshotLabel+snapshot.channel+' '+snapshot.asOf},published_ms:Date.parse(snapshot.asOf+'T00:00:00Z'),collected_ms:Date.now(),document:Array.from(raw),document_sha256:hash};
  // A lost receipt is checked through the same immutable ID before another attempt is allowed.
  let failure:unknown;try{await request({action:'fund_account_original_archive',profile_id:profile.id,original,authorized:true})}catch(e){failure=e}
  const reply=await request({action:'fund_original_candidate',profile_id:profile.id,original_id:original.id});const read=reply&&fundOriginalResult(reply);
  if(!read||read.id!==original.id||read.document_sha256!==hash||JSON.stringify(read.document)!==JSON.stringify(original.document))throw Error(failure?'保存结果待核对，请重新读取截图历史后重试':'截图保存回读不一致');
  onProgress({snapshot,id:original.id,profile:profile.id,account:account.id,collected:original.collected_ms,sha256:hash});
 }
}
