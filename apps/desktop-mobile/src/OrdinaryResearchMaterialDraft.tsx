import {createContext,useContext,useEffect,useRef,useState} from 'react';
import type {OriginalScope} from './researchOriginalDraft';
import {sha256} from './researchDocx';
export type MaterialKind='original'|'evidence';
export type MaterialAttachment={name:string;data:string;sha256:string};
export type MaterialSnapshot={version:1;kind:MaterialKind;input:Record<string,any>;refs:Record<string,string>;retry_id:string|null;pending:{id:string;kind:MaterialKind;fingerprint:string}|null};
type Receipt={revision:number;snapshot:MaterialSnapshot|null};
export type MaterialCheckpoint={markPending:(payload:Record<string,any>)=>Promise<void>;clearConfirmed:()=>Promise<void>;clearUncommitted:()=>Promise<void>;verifySaved?:()=>Promise<void>;discardUncommitted?:()=>Promise<void>};
type Client={namespace:string;request:(scope:OriginalScope,kind:MaterialKind,expected?:number,snapshot?:MaterialSnapshot|null)=>Promise<Receipt>};
export const OrdinaryResearchMaterialContext=createContext<Client|null>(null);
const id=(v:any)=>typeof v==='string'&&/^[0-9a-f]{32}$/.test(v),digest=(v:any)=>typeof v==='string'&&/^[0-9a-f]{64}$/.test(v);
const exact=(a:any,b:any):boolean=>a===b||Boolean(a&&b&&typeof a==='object'&&typeof b==='object'&&Array.isArray(a)===Array.isArray(b)&&Object.keys(a).length===Object.keys(b).length&&Object.keys(a).every(k=>Object.hasOwn(b,k)&&exact(a[k],b[k])));
const keys=(value:any,wanted:string)=>Boolean(value&&typeof value==='object'&&!Array.isArray(value)&&Object.keys(value).sort().join(',')===wanted.split(',').sort().join(','));
const scopeValid=(s:any)=>keys(s,'owner,catalog,entity')&&[s.owner,s.catalog,s.entity].every(id);
const text=(v:any,max=1048576)=>typeof v==='string'&&!v.includes('\0')&&new TextEncoder().encode(v).length<=max;
export function materialBytes(attachment:MaterialAttachment){const raw=atob(attachment.data);return Uint8Array.from(raw,c=>c.charCodeAt(0));}
export async function materialAttachment(file:Pick<File,'name'|'size'|'arrayBuffer'>):Promise<MaterialAttachment>{
 if(!text(file.name,2048)||/[\u0000-\u001f\u007f-\u009f]/.test(file.name)||!/^.+\.(txt|md|docx|pdf|png|jpe?g)$/i.test(file.name)||file.size<1||file.size>1048576)throw Error('原件文件名、格式或大小无效，原输入保留。');
 const bytes=new Uint8Array(await file.arrayBuffer());if(bytes.length!==file.size)throw Error('原件读取不完整，原输入保留。');
 let raw='';for(let i=0;i<bytes.length;i+=8192)raw+=String.fromCharCode(...bytes.subarray(i,i+8192));
 return {name:file.name,data:btoa(raw),sha256:await sha256(bytes)};
}
export async function materialFingerprint(fact:any):Promise<string>{
 const canonical=(v:any):any=>Array.isArray(v)?v.map(canonical):v&&typeof v==='object'?Object.fromEntries(Object.keys(v).sort().map(k=>[k,canonical(v[k])])):v;
 return sha256(new TextEncoder().encode(JSON.stringify(canonical(fact))));
}
async function validate(snapshot:any,kind:MaterialKind){
 if(snapshot===null)return;
 if(!keys(snapshot,'version,kind,input,refs,retry_id,pending')||snapshot.version!==1||snapshot.kind!==kind||!(snapshot.retry_id===null||id(snapshot.retry_id))||!snapshot.refs||Array.isArray(snapshot.refs)||Object.keys(snapshot.refs).some(k=>!id(k))||Object.values(snapshot.refs).some(v=>!digest(v)))throw Error('普通材料草稿版本或范围不匹配。');
 const input=snapshot.input;
 if(kind==='original'){
  if(!keys(input,'sourceKind,source,publishedUtc,text,attachment')||!['archive','url'].includes(input.sourceKind)||!text(input.source,2048)||!text(input.publishedUtc,128)||!text(input.text)||Object.keys(snapshot.refs).length)throw Error('普通原件输入无法核实。');
  const a=input.attachment;if(a!==null){if(!keys(a,'name,data,sha256')||!text(a.name,2048)||/[\u0000-\u001f\u007f-\u009f]/.test(a.name)||!/^.+\.(txt|md|docx|pdf|png|jpe?g)$/i.test(a.name)||typeof a.data!=='string'||a.data.length>1398104||!digest(a.sha256))throw Error('普通草稿原件无效。');const bytes=materialBytes(a);if(!bytes.length||bytes.length>1048576||btoa(atob(a.data))!==a.data||await sha256(bytes)!==a.sha256)throw Error('普通草稿原件字节或指纹不符，保留原材料。');}
 }else{
  const fields='sourceId,previousId,title,author,kind,start,end,locatorLabel,from,to,model,promptVersion';
  if(!keys(input,fields)||[input.sourceId,input.previousId].some(v=>v!==''&&!id(v))||!['public_fact','author_opinion','model_inference'].includes(input.kind)||!Number.isSafeInteger(input.start)||!Number.isSafeInteger(input.end)||input.start<0||input.end<input.start||['title','author','locatorLabel','from','to','model','promptVersion'].some(k=>!text(input[k],8192))||Object.keys(snapshot.refs).some(k=>![input.sourceId,input.previousId].includes(k))||[input.sourceId,input.previousId].some(v=>v&&!Object.hasOwn(snapshot.refs,v)))throw Error('普通证据输入或原记录指纹无法核实。');
 }
 if(snapshot.pending!==null&&(!keys(snapshot.pending,'id,kind,fingerprint')||!id(snapshot.pending.id)||snapshot.pending.kind!==kind||snapshot.retry_id!==snapshot.pending.id||!digest(snapshot.pending.fingerprint)))throw Error('普通材料未决标识无法核实。');
 if(new TextEncoder().encode(JSON.stringify(snapshot)).length>2097152)throw Error('普通材料草稿超过2MiB，原输入保留。');
}
export function ordinaryResearchMaterialClient(namespace:string):Client{
 if(!namespace||namespace.length>128||namespace.includes('\0'))throw Error('普通材料namespace无效。');
 const key='nanfeng.ordinary-research-materials.v1:'+encodeURIComponent(namespace);
 async function read(){
  const raw=window.localStorage.getItem(key);if(raw===null)return {clock:0,clocks:{original:0,evidence:0},records:[] as any[],raw};
  if(new TextEncoder().encode(raw).length>4194304)throw Error('普通材料存储超过4MiB。');const value=JSON.parse(raw);
  if(!keys(value,'version,namespace,clock,clocks,records')||value.version!==1||value.namespace!==namespace||!Number.isSafeInteger(value.clock)||value.clock<0||!keys(value.clocks,'original,evidence')||Object.values(value.clocks).some(v=>!Number.isSafeInteger(v)||Number(v)<0||Number(v)>value.clock)||!Array.isArray(value.records)||value.records.length>32)throw Error('普通材料存储损坏或namespace不匹配。');
  const seen=new Set();for(const r of value.records){if(!keys(r,'scope,kind,revision,snapshot')||!scopeValid(r.scope)||!['original','evidence'].includes(r.kind)||!Number.isSafeInteger(r.revision)||r.revision<1||r.revision>value.clock||r.snapshot===null)throw Error('普通材料记录范围不匹配。');const name=JSON.stringify([r.scope.owner,r.scope.catalog,r.scope.entity,r.kind]);if(seen.has(name))throw Error('普通材料范围重复。');seen.add(name);await validate(r.snapshot,r.kind);}
  return {...value,raw};
 }
 return {namespace,request:async(scope,kind,expected,snapshot)=>{
  if(!scopeValid(scope)||!['original','evidence'].includes(kind))throw Error('普通材料范围无效。');const stored=await read(),index=stored.records.findIndex((r:any)=>exact(r.scope,scope)&&r.kind===kind),old=index<0?{revision:stored.clocks[kind],snapshot:null}:stored.records[index];
  if(expected===undefined)return structuredClone({revision:old.revision,snapshot:old.snapshot});
  if(expected!==old.revision||stored.clock===Number.MAX_SAFE_INTEGER)throw Error('普通材料版本冲突，保留输入，请重新核对。');await validate(snapshot,kind);
  if(window.localStorage.getItem(key)!==stored.raw)throw Error('普通材料已被其他编辑改变，保留输入。');
  const next={scope,kind,revision:stored.clock+1,snapshot:structuredClone(snapshot)};
  if(snapshot===null){if(index>=0)stored.records.splice(index,1);}else if(index<0)stored.records.push(next);else stored.records[index]=next;
  stored.clocks[kind]=next.revision;const raw=JSON.stringify({version:1,namespace,clock:next.revision,clocks:stored.clocks,records:stored.records});if(stored.records.length>32||new TextEncoder().encode(raw).length>4194304)throw Error('普通材料数量或容量已达上限，请先明确丢弃已不用的草稿。');
  window.localStorage.setItem(key,raw);if(window.localStorage.getItem(key)!==raw)throw Error('普通材料写入未精确读回。');return {revision:next.revision,snapshot:next.snapshot};
 }};
}
export function useOrdinaryMaterialDraft(scope:OriginalScope,kind:MaterialKind,input:Record<string,any>,restore:(input:any,refs?:Record<string,string>)=>void,refs:Record<string,string>,onPending:(pending:NonNullable<MaterialSnapshot['pending']>)=>void,enabled:boolean){
 const inherited=useContext(OrdinaryResearchMaterialContext),client=enabled?inherited:null,key=JSON.stringify([scope.owner,scope.catalog,scope.entity])+':'+kind+':'+client?.namespace;
 const latest=useRef({input,restore,refs,onPending,key});latest.current={input,restore,refs,onPending,key};
 const state=useRef({revision:0,last:'',pending:null as MaterialSnapshot['pending'],retryId:null as string|null,generation:0,ready:!client,failure:false,queue:Promise.resolve()});
 const [notice,setNotice]=useState(''),[ready,setReady]=useState(!client),[retry,setRetry]=useState(0);
 const live=useRef(false);
 const previousKey=useRef<string|null>(null);
 async function write(snapshot:MaterialSnapshot|null){
  if(!client)return;const epoch=state.current.generation,issued=key;
  const operation=state.current.queue.then(async()=>{
   if(!live.current||epoch!==state.current.generation||issued!==latest.current.key)throw Error('材料草稿范围已变化，未覆盖新输入。');
   if(state.current.failure){const receipt=await client.request(scope,kind);if(!live.current||epoch!==state.current.generation||issued!==latest.current.key)throw Error('材料核对范围已变化，原输入保留。');const expected={version:1,kind,input:latest.current.input,refs:latest.current.refs,retry_id:state.current.retryId,pending:state.current.pending};if(!(receipt.revision===state.current.revision&&JSON.stringify(receipt.snapshot)===state.current.last)&&!exact(receipt.snapshot,expected)&&!exact(receipt.snapshot,snapshot))throw Error('材料草稿版本或正文已变化，原输入保留。');state.current.revision=receipt.revision;state.current.last=JSON.stringify(receipt.snapshot);state.current.failure=false;}
   const receipt=await client.request(scope,kind,state.current.revision,snapshot);
   if(!live.current||epoch!==state.current.generation||issued!==latest.current.key)throw Error('材料写入回执已过期，未覆盖新输入。');
   state.current.revision=receipt.revision;state.current.last=JSON.stringify(receipt.snapshot);
   if(!exact(receipt.snapshot,snapshot))throw Error('材料草稿未精确读回。');setNotice('');
  });state.current.queue=operation.catch(()=>{});try{await operation}catch(error){if(live.current&&issued===latest.current.key){state.current.failure=true;setNotice('本机草稿保存失败，当前输入保留：'+String(error));}throw error}
 }
 useEffect(()=>{
  if(previousKey.current!==null&&previousKey.current!==key){const empty=kind==='original'?{sourceKind:'archive',source:'',publishedUtc:'',text:'',attachment:null}:{sourceId:'',previousId:'',title:'',author:'',kind:'public_fact',start:0,end:0,locatorLabel:'',from:'',to:'',model:'',promptVersion:''};latest.current.restore(empty,{});latest.current.input=empty;latest.current.refs={};state.current.last='';state.current.retryId=null;}
  previousKey.current=key;
  live.current=true;const epoch=++state.current.generation,issued=key,initial=JSON.stringify(latest.current.input),priorLast=state.current.last;
  const preserveNew=retry>0&&state.current.ready&&priorLast!==''&&initial!==JSON.stringify(JSON.parse(priorLast)?.input);
  state.current.ready=!client;state.current.pending=null;state.current.failure=false;state.current.queue=Promise.resolve();setReady(!client);setNotice('');
  if(client)void client.request(scope,kind).then(receipt=>{
   if(!live.current||epoch!==state.current.generation||issued!==latest.current.key)return;
   if(initial!==JSON.stringify(latest.current.input))throw Error('读取期间已输入新内容，保留当前输入；请先核对旧草稿。');
   if(preserveNew){if(JSON.stringify(receipt.snapshot)!==priorLast)throw Error('本机旧草稿已改变，保留当前新输入与旧存储，未覆盖。');state.current.revision=receipt.revision;state.current.ready=true;setReady(true);setNotice('已核对本机旧版本，保留当前新输入。');return;}
   state.current.revision=receipt.revision;state.current.last=JSON.stringify(receipt.snapshot);
   state.current.retryId=receipt.snapshot?.retry_id??null;
   if(receipt.snapshot){latest.current.restore(receipt.snapshot.input,receipt.snapshot.refs);state.current.pending=receipt.snapshot.pending;if(receipt.snapshot.pending)latest.current.onPending(receipt.snapshot.pending);setNotice('已恢复普通未提交输入；原件须重新读取，授权与预览未恢复。');}
   state.current.ready=true;setReady(true);
  }).catch(error=>{if(live.current&&epoch===state.current.generation)setNotice('普通材料恢复失败，当前输入和存储保留：'+String(error));});
  return()=>{live.current=false;state.current.generation++;};
 },[key,retry]);
 useEffect(()=>{
  if(!client||!ready||!state.current.ready||state.current.pending)return;
  const snapshot:MaterialSnapshot={version:1,kind,input,refs,retry_id:state.current.retryId,pending:null};
  const empty=kind==='original'?!input.source&&!input.publishedUtc&&!input.text&&!input.attachment&&input.sourceKind==='archive':!input.sourceId&&!input.previousId&&!input.title&&!input.author&&!input.locatorLabel&&!input.from&&!input.to&&!input.model&&!input.promptVersion&&input.kind==='public_fact';
  const target=empty?null:snapshot;if(JSON.stringify(target)===state.current.last)return;
  void write(target).catch(()=>{});
 },[JSON.stringify(input),JSON.stringify(refs),ready,key]);
 const checkpoint:MaterialCheckpoint={verifySaved:async()=>{
  if(!client||!state.current.ready||state.current.pending||state.current.failure)throw Error('普通材料检查点或保存结果尚未核实，未切换。');
  const epoch=state.current.generation,issued=key,input=structuredClone(latest.current.input),refs=structuredClone(latest.current.refs),retry=state.current.retryId;
  await state.current.queue;
  const current=()=>live.current&&state.current.generation===epoch&&latest.current.key===issued&&state.current.ready&&!state.current.pending&&!state.current.failure&&exact(input,latest.current.input)&&exact(refs,latest.current.refs)&&retry===state.current.retryId;
  if(!current())throw Error('普通材料输入或范围已变化，未切换。');
  const expected={version:1,kind,input,refs,retry_id:retry,pending:null};
  const receipt=await client.request(scope,kind);
  if(!current()||receipt.revision!==state.current.revision||!exact(receipt.snapshot,expected)||!state.current.last||!exact(JSON.parse(state.current.last),expected))throw Error('普通材料未精确读回，未切换。');
 },markPending:async payload=>{
  if(!client)return;if(!state.current.ready)throw Error('普通材料检查点未就绪，未发送保存。');
  if(payload.kind!==kind||!id(payload.fact?.id)||!exact(payload.fact.scope,scope))throw Error('普通材料待保存范围不符。');
  const pending={id:payload.fact.id,kind,fingerprint:await materialFingerprint(payload.fact)};state.current.pending=pending;state.current.retryId=pending.id;
  await write({version:1,kind,input:latest.current.input,refs:latest.current.refs,retry_id:pending.id,pending});
 },clearConfirmed:async()=>{if(!client)return;await write(null);state.current.pending=null;state.current.retryId=null;},clearUncommitted:async()=>{if(!client)return;await write({version:1,kind,input:latest.current.input,refs:latest.current.refs,retry_id:state.current.retryId,pending:null});state.current.pending=null;}};
 checkpoint.discardUncommitted=async()=>{if(state.current.pending)throw Error('保存状态待核对，请先按原ID核对。');if(client&&!state.current.ready)throw Error('材料草稿尚未核实，未丢弃。');await checkpoint.clearConfirmed();restore(kind==='original'?{sourceKind:'archive',source:'',publishedUtc:'',text:'',attachment:null}:{sourceId:'',previousId:'',title:'',author:'',kind:'public_fact',start:0,end:0,locatorLabel:'',from:'',to:'',model:'',promptVersion:''});};
 async function discard(){try{await checkpoint.discardUncommitted!()}catch(error){setNotice(String(error))}}
 return {enabled:Boolean(client),ready,notice,checkpoint,discard,factId:()=>state.current.retryId??crypto.randomUUID().replaceAll('-',''),reload:()=>setRetry(v=>v+1)};
}
