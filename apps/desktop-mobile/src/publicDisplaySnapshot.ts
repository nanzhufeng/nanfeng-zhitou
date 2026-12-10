/** Public market responses only. Never store identity, account or portfolio data here. */
type Snapshot={body:string;fetchedMs:number};
const storageKey='nanfeng.public-display.v1',limit=1_500_000;
const indexKey='nanfeng.public-display.v2',slotKey=(slot:number)=>`${indexKey}.entry.${slot}`;
const persisted=new Map<string,{slot:number;value:Snapshot;size:number}>();
let memory:Record<string,Snapshot>|undefined;
function valid(v:Snapshot){return typeof v?.body==='string'&&v.body.length<=500_000&&Number.isSafeInteger(v.fetchedMs)&&v.fetchedMs>0&&v.fetchedMs<=Date.now()+300_000;}
function entries(){
 if(memory)return memory;memory={};
 try{
  const raw=localStorage.getItem(indexKey);
  if(raw&&raw.length<=16_384){const index=JSON.parse(raw);
   if(index.version===2&&Array.isArray(index.entries)&&index.entries.length<=16){
    const slots=new Set<number>();let size=raw.length;
    for(const pair of index.entries){
     if(!Array.isArray(pair)||pair.length!==2)continue;const [key,slot]=pair;
     if(typeof key!=='string'||key.length>2048||!Number.isInteger(slot)||slot<0||slot>=16||slots.has(slot))continue;slots.add(slot);
     try{const body=localStorage.getItem(slotKey(slot));if(!body||body.length>limit)continue;const item=JSON.parse(body);size+=body.length;
      // An interrupted index commit may leave a slot for another symbol. Never reuse it.
      if(size<=limit&&item.key===key&&valid(item.value)){memory[key]=item.value;persisted.set(key,{slot,value:item.value,size:body.length});}
     }catch{/* A damaged public slot must not hide other valid receipts. */}
    }
    return memory;
   }
  }
 }catch{/* Fall back to the earlier public projection if no valid index was read. */}
 try{const raw=localStorage.getItem(storageKey);if(raw&&raw.length<=limit){const value=JSON.parse(raw);if(value.version===1&&value.entries&&typeof value.entries==='object')for(const [key,item] of Object.entries(value.entries).slice(-16)){
  const v=item as Snapshot;if(valid(v))memory[key]=v;
 }}}catch{/* Unavailable or damaged display cache must not prevent opening a page. */}
 return memory;
}
export function publicSnapshotKey(kind:'quotes'|'chart'|'events',symbols:string[],range=''){return JSON.stringify([kind,symbols,range]);}
export function readPublicSnapshot<T>(key:string,parse:(snapshot:Snapshot)=>T):T|undefined{
 const value=entries()[key];if(!value)return;try{return parse(value)}catch{delete entries()[key];return;}
}
let pending:ReturnType<typeof setTimeout>|undefined,dirty=false,listening=false;
/** This public projection is disposable; memory publication never waits for disk. */
function flushPublicSnapshots(){
 clearTimeout(pending);pending=undefined;if(!dirty)return;
 const store=entries(),changed=new Map<string,string>();
 let size=16_384;
 for(const [key,value] of Object.entries(store)){
  const prior=persisted.get(key);
  if(prior?.value.body===value.body&&prior.value.fetchedMs===value.fetchedMs)size+=prior.size;
  else{const raw=JSON.stringify({key,value});changed.set(key,raw);size+=raw.length;}
 }
 while(Object.keys(store).length>16||size>limit){const oldest=Object.keys(store)[0];size-=changed.get(oldest)?.length??persisted.get(oldest)?.size??0;delete store[oldest];changed.delete(oldest);}
 const used=new Set<number>(),next=new Map<string,{slot:number;value:Snapshot;size:number}>();
 for(const key of Object.keys(store)){const prior=persisted.get(key);if(prior){used.add(prior.slot);next.set(key,{...prior,value:store[key],size:changed.get(key)?.length??prior.size});}}
 for(const key of Object.keys(store))if(!next.has(key)){let slot=0;while(used.has(slot))slot++;used.add(slot);next.set(key,{slot,value:store[key],size:changed.get(key)!.length});}
 try{
  for(const [key,raw] of changed)localStorage.setItem(slotKey(next.get(key)!.slot),raw);
  // Commit the small directory last. Fixed slots bound even interrupted migrations.
  localStorage.setItem(indexKey,JSON.stringify({version:2,entries:Object.keys(store).map(key=>[key,next.get(key)!.slot])}));
  persisted.clear();for(const [key,value] of next)persisted.set(key,value);dirty=false;
  try{localStorage.removeItem(storageKey);for(let slot=0;slot<16;slot++)if(!used.has(slot))localStorage.removeItem(slotKey(slot));}catch{/* Cleanup failure cannot invalidate a committed directory. */}
 }catch{/* Keep current memory and retry on the next update or page hide. */}
}
/** Called only after the source response has passed its domain parser. */
export function savePublicSnapshot(key:string,value:Snapshot){
 if(value.body.length>500_000)return;const store=entries(),prior=store[key];
 // An already persisted receipt needs no new projection write on page return.
 // A failed prior flush stays dirty so the same receipt can still retry it.
 if(!dirty&&prior?.body===value.body&&prior.fetchedMs===value.fetchedMs)return;
 delete store[key];store[key]=value;
 // Bound the in-memory batch without repeatedly serializing every large body.
 let size=Object.entries(store).reduce((n,[k,v])=>n+k.length+v.body.length+64,0);
 while(Object.keys(store).length>16||size>limit){const oldest=Object.keys(store)[0];size-=oldest.length+store[oldest].body.length+64;delete store[oldest];}
 dirty=true;
 if(pending===undefined)pending=setTimeout(flushPublicSnapshots,0);
 if(!listening&&typeof window!=='undefined'){listening=true;window.addEventListener('pagehide',flushPublicSnapshots);}
}
